use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::io::{self, BufRead, Write};

const N: usize = 30;
const E: usize = N - 1;
const Q: usize = 1000;
const MIN_EDGE_COST: f64 = 100.0;
const BIAS_LIMIT: f64 = 2000.0;
const BIAS_BETA: f64 = 1.00;
const BIAS_DECAY: f64 = 0.9995;
const RESIDUAL_LIMIT: f64 = 2500.0;
const RESIDUAL_RATE: f64 = 0.25;
const HV_REFIT_START: usize = 200;
const HV_REFIT_INTERVAL: usize = 100;
const HV_REFIT_RIDGE: f64 = 50.0;
const HV_REFIT_BLEND: f64 = 0.20;
const HV_DIM: usize = 2 * N;
const POSTERIOR_SIGMA2_MIN: f64 = 100.0;
const POSTERIOR_SIGMA2_MAX: f64 = 100000.0;

#[derive(Clone, Copy)]
struct Pos {
    i: usize,
    j: usize,
}

#[derive(Clone)]
struct Features {
    h: [f64; N],
    v: [f64; N],
    hr: [[f64; 2]; N],
    vr: [[f64; 2]; N],
    edges: Vec<Edge>,
    steps: usize,
}

#[derive(Clone, Copy)]
enum Edge {
    Horizontal { row: usize, col: usize },
    Vertical { row: usize, col: usize },
}

struct Candidate {
    path: String,
    features: Features,
    evaluation_cost: f64,
    posterior_std: f64,
}

struct Model {
    h: [f64; N],
    v: [f64; N],
    hr: [[f64; 2]; N],
    vr: [[f64; 2]; N],
    h_bias: [[f64; E]; N],
    v_bias: [[f64; N]; E],
    h_bias_count: [[usize; E]; N],
    v_bias_count: [[usize; N]; E],
    observations: Vec<Observation>,
    posterior_inv: [[f64; HV_DIM]; HV_DIM],
    posterior_sigma2: f64,
    posterior_ready: bool,
}

#[derive(Clone)]
struct Observation {
    features: Features,
    observed: f64,
    query_index: usize,
}

#[derive(Clone, Copy)]
struct State {
    cost: f64,
    node: usize,
}

impl Eq for State {}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost && self.node == other.node
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(Ordering::Equal)
            .then_with(|| self.node.cmp(&other.node))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Model {
    fn new() -> Self {
        Self {
            h: [5000.0; N],
            v: [5000.0; N],
            hr: [[0.0; 2]; N],
            vr: [[0.0; 2]; N],
            h_bias: [[0.0; E]; N],
            v_bias: [[0.0; N]; E],
            h_bias_count: [[0; E]; N],
            v_bias_count: [[0; N]; E],
            observations: Vec::new(),
            posterior_inv: [[0.0; HV_DIM]; HV_DIM],
            posterior_sigma2: 0.0,
            posterior_ready: false,
        }
    }

    fn horizontal_side(col: usize) -> usize {
        if col < 15 {
            0
        } else {
            1
        }
    }

    fn vertical_side(row: usize) -> usize {
        if row < 15 {
            0
        } else {
            1
        }
    }

    fn horizontal_cost(&self, row: usize, col: usize) -> f64 {
        let side = Self::horizontal_side(col);
        (self.h[row] + self.hr[row][side] + self.h_bias[row][col]).max(MIN_EDGE_COST)
    }

    fn vertical_cost(&self, row: usize, col: usize) -> f64 {
        let side = Self::vertical_side(row);
        (self.v[col] + self.vr[col][side] + self.v_bias[row][col]).max(MIN_EDGE_COST)
    }

    fn residual_enabled(query_index: usize) -> bool {
        query_index >= 200
    }

    fn horizontal_cost_at(&self, row: usize, col: usize, query_index: usize) -> f64 {
        if Self::residual_enabled(query_index) {
            self.horizontal_cost(row, col)
        } else {
            (self.h[row] + self.h_bias[row][col]).max(MIN_EDGE_COST)
        }
    }

    fn vertical_cost_at(&self, row: usize, col: usize, query_index: usize) -> f64 {
        if Self::residual_enabled(query_index) {
            self.vertical_cost(row, col)
        } else {
            (self.v[col] + self.v_bias[row][col]).max(MIN_EDGE_COST)
        }
    }

    fn estimate_with_bias(&self, features: &Features, query_index: usize) -> f64 {
        features
            .edges
            .iter()
            .map(|&edge| match edge {
                Edge::Horizontal { row, col } => self.horizontal_cost_at(row, col, query_index),
                Edge::Vertical { row, col } => self.vertical_cost_at(row, col, query_index),
            })
            .sum()
    }

    fn estimate(&self, features: &Features, query_index: usize) -> f64 {
        let mut cost = 0.0;
        let use_residual = Self::residual_enabled(query_index);
        for i in 0..N {
            cost += features.h[i] * self.h[i];
            cost += features.v[i] * self.v[i];
            if use_residual {
                for side in 0..2 {
                    cost += features.hr[i][side] * self.hr[i][side];
                    cost += features.vr[i][side] * self.vr[i][side];
                }
            }
        }
        cost
    }

    fn residual_contribution(&self, features: &Features, query_index: usize) -> f64 {
        if !Self::residual_enabled(query_index) {
            return 0.0;
        }
        let mut cost = 0.0;
        for i in 0..N {
            for side in 0..2 {
                cost += features.hr[i][side] * self.hr[i][side];
                cost += features.vr[i][side] * self.vr[i][side];
            }
        }
        cost
    }

    fn bias_contribution(&self, features: &Features) -> f64 {
        features
            .edges
            .iter()
            .map(|&edge| match edge {
                Edge::Horizontal { row, col } => self.h_bias[row][col],
                Edge::Vertical { row, col } => self.v_bias[row][col],
            })
            .sum()
    }

    fn update(&mut self, features: &Features, observed: f64, query_index: usize) {
        let pred = self.estimate(features, query_index);
        let err = observed - pred;
        let use_residual = Self::residual_enabled(query_index);
        let mut den = 5.0;
        for i in 0..N {
            den += features.h[i] * features.h[i];
            den += features.v[i] * features.v[i];
            if use_residual {
                for side in 0..2 {
                    den += features.hr[i][side] * features.hr[i][side];
                    den += features.vr[i][side] * features.vr[i][side];
                }
            }
        }

        let eta = if query_index < 100 {
            0.70
        } else if query_index < 400 {
            0.40
        } else {
            0.16
        };

        for i in 0..N {
            self.h[i] = (self.h[i] + eta * err * features.h[i] / den).max(MIN_EDGE_COST);
            self.v[i] = (self.v[i] + eta * err * features.v[i] / den).max(MIN_EDGE_COST);
            if use_residual {
                for side in 0..2 {
                    self.hr[i][side] = (self.hr[i][side]
                        + RESIDUAL_RATE * eta * err * features.hr[i][side] / den)
                        .clamp(-RESIDUAL_LIMIT, RESIDUAL_LIMIT);
                    self.vr[i][side] = (self.vr[i][side]
                        + RESIDUAL_RATE * eta * err * features.vr[i][side] / den)
                        .clamp(-RESIDUAL_LIMIT, RESIDUAL_LIMIT);
                }
            }
        }

        let bias_err = observed - self.estimate_with_bias(features, query_index);

        for row in 0..N {
            for col in 0..E {
                self.h_bias[row][col] *= BIAS_DECAY;
            }
        }
        for row in 0..E {
            for col in 0..N {
                self.v_bias[row][col] *= BIAS_DECAY;
            }
        }

        if features.steps > 0 {
            let unit_delta = bias_err / features.steps as f64;
            for &edge in &features.edges {
                match edge {
                    Edge::Horizontal { row, col } => {
                        let lr =
                            BIAS_BETA / (1.0 + self.h_bias_count[row][col] as f64 / 8.0).sqrt();
                        self.h_bias[row][col] = (self.h_bias[row][col] + lr * unit_delta)
                            .clamp(-BIAS_LIMIT, BIAS_LIMIT);
                        self.h_bias_count[row][col] += 1;
                    }
                    Edge::Vertical { row, col } => {
                        let lr =
                            BIAS_BETA / (1.0 + self.v_bias_count[row][col] as f64 / 8.0).sqrt();
                        self.v_bias[row][col] = (self.v_bias[row][col] + lr * unit_delta)
                            .clamp(-BIAS_LIMIT, BIAS_LIMIT);
                        self.v_bias_count[row][col] += 1;
                    }
                }
            }
        }

        self.observations.push(Observation {
            features: features.clone(),
            observed,
            query_index,
        });
        if query_index + 1 >= HV_REFIT_START && (query_index + 1) % HV_REFIT_INTERVAL == 0 {
            self.refit_hv();
        }
    }

    fn refit_hv(&mut self) {
        let mut mat = vec![vec![0.0; HV_DIM]; HV_DIM];
        let mut rhs = vec![0.0; HV_DIM];
        for i in 0..N {
            mat[i][i] += HV_REFIT_RIDGE;
            rhs[i] += HV_REFIT_RIDGE * self.h[i];
            mat[N + i][N + i] += HV_REFIT_RIDGE;
            rhs[N + i] += HV_REFIT_RIDGE * self.v[i];
        }

        for obs in &self.observations {
            let target = obs.observed
                - self.residual_contribution(&obs.features, obs.query_index)
                - self.bias_contribution(&obs.features);
            let mut indices = Vec::with_capacity(60);
            for i in 0..N {
                if obs.features.h[i] != 0.0 {
                    indices.push((i, obs.features.h[i]));
                }
                if obs.features.v[i] != 0.0 {
                    indices.push((N + i, obs.features.v[i]));
                }
            }
            for &(a, ca) in &indices {
                rhs[a] += ca * target;
                for &(b, cb) in &indices {
                    mat[a][b] += ca * cb;
                }
            }
        }

        let posterior_mat = mat.clone();
        if let Some(solution) = solve_linear_system(mat, rhs) {
            self.update_posterior(&posterior_mat, &solution);
            for i in 0..N {
                self.h[i] = (self.h[i] * (1.0 - HV_REFIT_BLEND) + solution[i] * HV_REFIT_BLEND)
                    .clamp(MIN_EDGE_COST, 10000.0);
                self.v[i] = (self.v[i] * (1.0 - HV_REFIT_BLEND) + solution[N + i] * HV_REFIT_BLEND)
                    .clamp(MIN_EDGE_COST, 10000.0);
            }
        }
    }

    fn update_posterior(&mut self, mat: &[Vec<f64>], solution: &[f64]) {
        let Some(inv) = invert_matrix(mat.to_vec()) else {
            self.posterior_ready = false;
            return;
        };

        for i in 0..HV_DIM {
            for j in 0..HV_DIM {
                self.posterior_inv[i][j] = inv[i][j];
            }
        }

        let mut se = 0.0;
        for obs in &self.observations {
            let target = obs.observed
                - self.residual_contribution(&obs.features, obs.query_index)
                - self.bias_contribution(&obs.features);
            let mut pred = 0.0;
            for i in 0..N {
                pred += obs.features.h[i] * solution[i];
                pred += obs.features.v[i] * solution[N + i];
            }
            let err = target - pred;
            se += err * err;
        }

        let denom = self.observations.len().max(1) as f64;
        self.posterior_sigma2 = (se / denom).clamp(POSTERIOR_SIGMA2_MIN, POSTERIOR_SIGMA2_MAX);
        self.posterior_ready = true;
    }

    fn posterior_std(&self, features: &Features) -> f64 {
        if !self.posterior_ready {
            return 0.0;
        }

        let mut indices = Vec::with_capacity(HV_DIM);
        for i in 0..N {
            if features.h[i] != 0.0 {
                indices.push((i, features.h[i]));
            }
            if features.v[i] != 0.0 {
                indices.push((N + i, features.v[i]));
            }
        }

        let mut variance = 0.0;
        for &(a, ca) in &indices {
            for &(b, cb) in &indices {
                variance += ca * self.posterior_inv[a][b] * cb;
            }
        }
        (self.posterior_sigma2 * variance.max(0.0)).sqrt()
    }
}

fn solve_linear_system(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for col in 0..n {
        let mut pivot = col;
        for row in col + 1..n {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        if a[pivot][col].abs() < 1e-9 {
            return None;
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        let div = a[col][col];
        for j in col..n {
            a[col][j] /= div;
        }
        b[col] /= div;
        for row in 0..n {
            if row == col {
                continue;
            }
            let factor = a[row][col];
            if factor == 0.0 {
                continue;
            }
            for j in col..n {
                a[row][j] -= factor * a[col][j];
            }
            b[row] -= factor * b[col];
        }
    }
    Some(b)
}

fn invert_matrix(mut a: Vec<Vec<f64>>) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let mut inv = vec![vec![0.0; n]; n];
    for (i, row) in inv.iter_mut().enumerate() {
        row[i] = 1.0;
    }

    for col in 0..n {
        let mut pivot = col;
        for row in col + 1..n {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        if a[pivot][col].abs() < 1e-9 {
            return None;
        }
        a.swap(col, pivot);
        inv.swap(col, pivot);

        let div = a[col][col];
        for j in 0..n {
            a[col][j] /= div;
            inv[col][j] /= div;
        }

        for row in 0..n {
            if row == col {
                continue;
            }
            let factor = a[row][col];
            if factor == 0.0 {
                continue;
            }
            for j in 0..n {
                a[row][j] -= factor * a[col][j];
                inv[row][j] -= factor * inv[col][j];
            }
        }
    }

    Some(inv)
}

fn append_vertical(path: &mut String, from: usize, to: usize) {
    if from < to {
        for _ in from..to {
            path.push('D');
        }
    } else {
        for _ in to..from {
            path.push('U');
        }
    }
}

fn append_horizontal(path: &mut String, from: usize, to: usize) {
    if from < to {
        for _ in from..to {
            path.push('R');
        }
    } else {
        for _ in to..from {
            path.push('L');
        }
    }
}

fn make_l_path(s: Pos, t: Pos, horizontal_first: bool) -> String {
    let mut path = String::new();
    if horizontal_first {
        append_horizontal(&mut path, s.j, t.j);
        append_vertical(&mut path, s.i, t.i);
    } else {
        append_vertical(&mut path, s.i, t.i);
        append_horizontal(&mut path, s.j, t.j);
    }
    path
}

fn make_vhv_path(s: Pos, t: Pos, row: usize) -> String {
    let mut path = String::new();
    append_vertical(&mut path, s.i, row);
    append_horizontal(&mut path, s.j, t.j);
    append_vertical(&mut path, row, t.i);
    path
}

fn make_hvh_path(s: Pos, t: Pos, col: usize) -> String {
    let mut path = String::new();
    append_horizontal(&mut path, s.j, col);
    append_vertical(&mut path, s.i, t.i);
    append_horizontal(&mut path, col, t.j);
    path
}

fn dijkstra_path(
    s: Pos,
    t: Pos,
    model: &Model,
    query_index: usize,
    step_penalty: f64,
) -> Option<String> {
    let margin = if query_index < 200 {
        return None;
    } else if query_index < 500 {
        2
    } else if query_index < 800 {
        5
    } else {
        8
    };

    let row_min = s.i.min(t.i).saturating_sub(margin);
    let row_max = (s.i.max(t.i) + margin).min(N - 1);
    let col_min = s.j.min(t.j).saturating_sub(margin);
    let col_max = (s.j.max(t.j) + margin).min(N - 1);
    let start = s.i * N + s.j;
    let goal = t.i * N + t.j;
    let mut dist = vec![f64::INFINITY; N * N];
    let mut prev = vec![None::<(usize, u8)>; N * N];
    let mut heap = BinaryHeap::new();

    dist[start] = 0.0;
    heap.push(State {
        cost: 0.0,
        node: start,
    });

    while let Some(State { cost, node }) = heap.pop() {
        if node == goal {
            break;
        }
        if cost > dist[node] {
            continue;
        }

        let i = node / N;
        let j = node % N;
        let mut relax = |ni: usize, nj: usize, ch: u8, edge_cost: f64| {
            let next = ni * N + nj;
            let next_cost = cost + edge_cost + step_penalty;
            if next_cost < dist[next] {
                dist[next] = next_cost;
                prev[next] = Some((node, ch));
                heap.push(State {
                    cost: next_cost,
                    node: next,
                });
            }
        };

        if i > row_min {
            relax(
                i - 1,
                j,
                b'U',
                model.vertical_cost_at(i - 1, j, query_index),
            );
        }
        if i < row_max {
            relax(i + 1, j, b'D', model.vertical_cost_at(i, j, query_index));
        }
        if j > col_min {
            relax(
                i,
                j - 1,
                b'L',
                model.horizontal_cost_at(i, j - 1, query_index),
            );
        }
        if j < col_max {
            relax(i, j + 1, b'R', model.horizontal_cost_at(i, j, query_index));
        }
    }

    if !dist[goal].is_finite() {
        return None;
    }

    let mut cur = goal;
    let mut chars = Vec::new();
    while cur != start {
        let (p, ch) = prev[cur]?;
        chars.push(ch as char);
        cur = p;
    }
    chars.reverse();
    let extra = if query_index < 500 { 8 } else { 16 };
    let manhattan = s.i.abs_diff(t.i) + s.j.abs_diff(t.j);
    if chars.len() > manhattan + extra {
        return None;
    }
    Some(chars.into_iter().collect())
}

fn path_features(s: Pos, path: &str) -> Features {
    let mut features = Features {
        h: [0.0; N],
        v: [0.0; N],
        hr: [[0.0; 2]; N],
        vr: [[0.0; 2]; N],
        edges: Vec::with_capacity(path.len()),
        steps: 0,
    };
    let mut i = s.i;
    let mut j = s.j;

    for ch in path.bytes() {
        match ch {
            b'U' => {
                features.v[j] += 1.0;
                features.vr[j][Model::vertical_side(i - 1)] += 1.0;
                features.edges.push(Edge::Vertical { row: i - 1, col: j });
                i -= 1;
            }
            b'D' => {
                features.v[j] += 1.0;
                features.vr[j][Model::vertical_side(i)] += 1.0;
                features.edges.push(Edge::Vertical { row: i, col: j });
                i += 1;
            }
            b'L' => {
                features.h[i] += 1.0;
                features.hr[i][Model::horizontal_side(j - 1)] += 1.0;
                features.edges.push(Edge::Horizontal { row: i, col: j - 1 });
                j -= 1;
            }
            b'R' => {
                features.h[i] += 1.0;
                features.hr[i][Model::horizontal_side(j)] += 1.0;
                features.edges.push(Edge::Horizontal { row: i, col: j });
                j += 1;
            }
            _ => unreachable!(),
        }
        features.steps += 1;
    }

    features
}

fn is_valid_path(s: Pos, t: Pos, path: &str) -> bool {
    let mut visited = [[false; N]; N];
    let mut i = s.i;
    let mut j = s.j;
    visited[i][j] = true;

    for ch in path.bytes() {
        match ch {
            b'U' => {
                if i == 0 {
                    return false;
                }
                i -= 1;
            }
            b'D' => {
                if i + 1 >= N {
                    return false;
                }
                i += 1;
            }
            b'L' => {
                if j == 0 {
                    return false;
                }
                j -= 1;
            }
            b'R' => {
                if j + 1 >= N {
                    return false;
                }
                j += 1;
            }
            _ => return false,
        }

        if visited[i][j] {
            return false;
        }
        visited[i][j] = true;
    }

    i == t.i && j == t.j
}

fn detour_penalty(query_index: usize) -> f64 {
    if query_index < 200 {
        1000.0
    } else if query_index < 500 {
        300.0
    } else {
        0.0
    }
}

fn build_candidate(s: Pos, path: String, model: &Model, query_index: usize) -> Candidate {
    let features = path_features(s, &path);
    let estimated_cost = model.estimate_with_bias(&features, query_index);
    let evaluation_cost = estimated_cost + detour_penalty(query_index) * features.steps as f64;
    let posterior_std = model.posterior_std(&features);
    Candidate {
        path,
        features,
        evaluation_cost,
        posterior_std,
    }
}

fn consider_candidate(
    best: &mut Option<Candidate>,
    s: Pos,
    t: Pos,
    path: String,
    model: &Model,
    query_index: usize,
) {
    if !is_valid_path(s, t, &path) {
        return;
    }

    let candidate = build_candidate(s, path, model, query_index);
    let _ = candidate.posterior_std;
    if best
        .as_ref()
        .is_none_or(|current| candidate.evaluation_cost < current.evaluation_cost)
    {
        *best = Some(candidate);
    }
}

fn choose_path(s: Pos, t: Pos, model: &Model, query_index: usize) -> Candidate {
    let mut best = None;
    consider_candidate(&mut best, s, t, make_l_path(s, t, true), model, query_index);
    consider_candidate(
        &mut best,
        s,
        t,
        make_l_path(s, t, false),
        model,
        query_index,
    );

    for row in 0..N {
        consider_candidate(
            &mut best,
            s,
            t,
            make_vhv_path(s, t, row),
            model,
            query_index,
        );
    }
    for col in 0..N {
        consider_candidate(
            &mut best,
            s,
            t,
            make_hvh_path(s, t, col),
            model,
            query_index,
        );
    }
    for step_penalty in [0.0, 100.0, 300.0] {
        if let Some(path) = dijkstra_path(s, t, model, query_index, step_penalty) {
            consider_candidate(&mut best, s, t, path, model, query_index);
        }
    }

    let candidate = best.expect("at least one L-shaped path must be valid");
    debug_assert!(is_valid_path(s, t, &candidate.path));
    candidate
}

fn main() {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let stdout = io::stdout();
    let mut writer = io::BufWriter::new(stdout.lock());
    let mut line = String::new();
    let mut model = Model::new();

    for query_index in 0..Q {
        line.clear();
        if reader.read_line(&mut line).unwrap() == 0 {
            break;
        }
        let nums: Vec<usize> = line
            .split_whitespace()
            .map(|x| x.parse::<usize>().unwrap())
            .collect();
        let s = Pos {
            i: nums[0],
            j: nums[1],
        };
        let t = Pos {
            i: nums[2],
            j: nums[3],
        };

        let candidate = choose_path(s, t, &model, query_index);
        writeln!(writer, "{}", candidate.path).unwrap();
        writer.flush().unwrap();

        line.clear();
        if reader.read_line(&mut line).unwrap() == 0 {
            break;
        }
        let observed = line.trim().parse::<f64>().unwrap();
        model.update(&candidate.features, observed, query_index);
    }
}
