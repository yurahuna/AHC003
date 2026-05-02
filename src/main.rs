use std::io::{self, BufRead, Write};

const N: usize = 30;
const Q: usize = 1000;

#[derive(Clone, Copy)]
struct Pos {
    i: usize,
    j: usize,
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

fn estimated_l_cost(s: Pos, t: Pos) -> i64 {
    ((s.i.abs_diff(t.i) + s.j.abs_diff(t.j)) as i64) * 5000
}

fn choose_path(s: Pos, t: Pos) -> String {
    let horizontal_first = make_l_path(s, t, true);
    let vertical_first = make_l_path(s, t, false);

    let horizontal_cost = estimated_l_cost(s, t);
    let vertical_cost = estimated_l_cost(s, t);

    let path = if horizontal_cost <= vertical_cost {
        horizontal_first
    } else {
        vertical_first
    };
    debug_assert!(is_valid_path(s, t, &path));
    path
}

fn main() {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let stdout = io::stdout();
    let mut writer = io::BufWriter::new(stdout.lock());
    let mut line = String::new();

    for _ in 0..Q {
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

        let path = choose_path(s, t);
        writeln!(writer, "{path}").unwrap();
        writer.flush().unwrap();

        line.clear();
        if reader.read_line(&mut line).unwrap() == 0 {
            break;
        }
        let _observed = line.trim().parse::<i64>().unwrap();
    }
}
