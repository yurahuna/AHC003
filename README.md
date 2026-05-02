# AHC-template
Template repository for AHC

## Directory Structure
- .github/skills/ahc: AHC用の開発ワークフロースキル
- scripts: テストやスコア計算用のスクリプトを配置
- src: Rustのソースコードを配置
- tools/in: テスト入力を配置
- tools/out: テスト出力を配置

## Codespaces
Codespaces では [.devcontainer/devcontainer.json](.devcontainer/devcontainer.json) を使用し、作成時に [.devcontainer/postCreate.sh](.devcontainer/postCreate.sh) から rustup で Rust stable をインストールします。

## 変更履歴
| タイムスタンプ (JST) | 変更内容 | スコア | コミット |
| --- | --- | --- | --- |
| 2026-03-29 17:23:02 JST | AHC向けのディレクトリ構成、RustのCargoプロジェクト土台、Codespaces用devcontainer設定を追加 | 未実施 | いいえ |

## AHC003 実験結果

| Step | 内容 | Avg Score | Max Time | AC | 採否 | 備考 |
|---|---:|---:|---:|---:|---|---|
| baseline | 現状確認・評価基盤 | 0.00 | 4 ms | 0/100 | baseline | 直前 best: なし。solver は空実装のまま評価。ログ: `tools/out/step00_baseline.txt` |
| Step 1 | 安定な L 字ベースライン | 626,099,555.06 | 74 ms | 100/100 | 採用 | 直前 best: 0.00。横優先/縦優先 L 字候補のみ。ログ: `tools/out/step01_l_shape.txt` |
| Step 2 | H[30], V[30] の 60 変数 SGD | 713,784,952.56 | 72 ms | 100/100 | 採用 | 直前 best: 626,099,555.06。L 字 2 候補を推定コストで選択。ログ: `tools/out/step02_60var_sgd.txt` |
| Step 3 | 全行経由・全列経由候補の追加 | 864,081,513.66 | 101 ms | 100/100 | 採用 | 直前 best: 713,784,952.56。合法性チェックを通る V-H-V/H-V-H 候補を追加。ログ: `tools/out/step03_all_rows_cols.txt` |
| Step 4 | 遠回り抑制 penalty | 864,103,501.80 | 94 ms | 100/100 | 採用 | 直前 best: 864,081,513.66。`k<200:1000`, `k<500:300`, else `0`。ログ: `tools/out/step04_detour_penalty.txt` |
| Step 5 | 推定重みによる矩形制限 Dijkstra 候補 | 908,104,348.58 | 109 ms | 100/100 | 採用 | 直前 best: 864,103,501.80。`k<200` 無効、`k<500` margin 2、以降 margin 5。ログ: `tools/out/step05_rect_dijkstra.txt` |
| Step 6A | SGD 安定化: err を pred の ±15% に clip | 888,565,850.77 | 117 ms | 100/100 | 不採用 | 直前 best: 908,104,348.58。学習が鈍り平均悪化。ログ: `tools/out/step06a_err_clip.txt` |
| Step 6B | SGD 安定化: eta を 0.25/0.15/0.06 に縮小 | 902,344,460.16 | 122 ms | 100/100 | 不採用 | 直前 best: 908,104,348.58。平均悪化。ログ: `tools/out/step06b_smaller_eta.txt` |
| Step 6C | SGD 安定化: lambda=10 | 906,001,286.80 | 113 ms | 100/100 | 不採用 | 直前 best: 908,104,348.58。平均悪化。ログ: `tools/out/step06c_lambda10.txt` |
| Step 7 | 120 変数の固定 15 分割モデル | 906,121,215.73 | 116 ms | 100/100 | 不採用 | 直前 best: 908,104,348.58。固定分割では平均悪化。ログ: `tools/out/step07_fixed_split_120.txt` |
| Step 8 | 分割位置の軽い探索 | - | - | - | スキップ | Step 7 が不採用のため実施せず。 |
| Step 9 | 個別辺 bias の弱い補正 | 912,040,323.48 | 120 ms | 100/100 | 採用 | 直前 best: 908,104,348.58。`beta=0.02`, bias clip `[-2000,2000]`。ログ: `tools/out/step09_edge_bias.txt` |
| Step 10A | parameter tuning: bias beta=0.01 | 909,921,258.96 | 120 ms | 100/100 | 不採用 | 直前 best: 912,040,323.48。平均悪化。ログ: `tools/out/step10a_bias_beta_001.txt` |
| Step 10B | parameter tuning: bias beta=0.05 | 915,794,264.87 | 128 ms | 100/100 | 候補 | 直前 best: 912,040,323.48。改善したが beta=1.00 が上回った。ログ: `tools/out/step10b_bias_beta_005.txt` |
| Step 10C | parameter tuning: bias beta=0.10 | 919,378,344.65 | 126 ms | 100/100 | 候補 | 直前 best: 912,040,323.48。改善したが beta=1.00 が上回った。ログ: `tools/out/step10c_bias_beta_010.txt` |
| Step 10D | parameter tuning: bias beta=0.20 | 925,889,802.09 | 134 ms | 100/100 | 候補 | 直前 best: 912,040,323.48。改善したが beta=1.00 が上回った。ログ: `tools/out/step10d_bias_beta_020.txt` |
| Step 10E | parameter tuning: bias beta=0.50 | 937,297,000.77 | 122 ms | 100/100 | 候補 | 直前 best: 912,040,323.48。改善したが beta=1.00 が上回った。ログ: `tools/out/step10e_bias_beta_050.txt` |
| Step 10F | parameter tuning: bias beta=1.00 | 938,514,190.30 | 124 ms | 100/100 | 採用 | 直前 best: 912,040,323.48。beta 探索で最良。ログ: `tools/out/step10f_bias_beta_100.txt` |
| Step 10G | parameter tuning: bias beta=2.00 | 909,558,144.17 | 121 ms | 100/100 | 不採用 | 直前 best: 912,040,323.48。過補正で平均悪化。ログ: `tools/out/step10g_bias_beta_200.txt` |
| Step 10H | parameter tuning: Dijkstra start=100 | 936,588,834.24 | 134 ms | 100/100 | 不採用 | 直前 best: 938,514,190.30。開始が早すぎて平均悪化。ログ: `tools/out/step10h_dijkstra_start100.txt` |
| Step 10I | parameter tuning: Dijkstra start=300 | 937,450,331.53 | 121 ms | 100/100 | 不採用 | 直前 best: 938,514,190.30。開始が遅く平均悪化。ログ: `tools/out/step10i_dijkstra_start300.txt` |
| Step 10J | parameter tuning: Dijkstra margin=3/7 | 938,291,223.62 | 131 ms | 100/100 | 不採用 | 直前 best: 938,514,190.30。わずかに平均悪化。ログ: `tools/out/step10j_dijkstra_margin_3_7.txt` |
| Step 10K | parameter tuning: detour penalty 無効 | 936,911,442.76 | 129 ms | 100/100 | 不採用 | 直前 best: 938,514,190.30。平均悪化。ログ: `tools/out/step10k_no_detour_penalty.txt` |
| Step 10L | parameter tuning: eta=0.50/0.30/0.12 | 938,944,026.83 | 128 ms | 100/100 | 候補 | 直前 best: 938,514,190.30。改善したが eta=0.70/0.40/0.16 が上回った。ログ: `tools/out/step10l_eta_large.txt` |
| Step 10M | parameter tuning: eta=0.70/0.40/0.16 | 939,215,411.63 | 219 ms | 100/100 | 採用 | 直前 best: 938,514,190.30。eta 探索で最良。ログ: `tools/out/step10m_eta_larger.txt` |
| Step 10N | parameter tuning: eta=1.00/0.60/0.24 | 935,224,632.77 | 186 ms | 100/100 | 不採用 | 直前 best: 938,514,190.30。更新過大で平均悪化。ログ: `tools/out/step10n_eta_very_large.txt` |
| Step 11A | residual split 補正、固定分割15 rate=0.25 | 940,122,642.02 | 187 ms | 100/100 | 採用 | 直前 best: 939,215,411.63。H/V を維持し HR/VR residual を追加。ログ: `tools/out/step11a_residual_split_fixed15.txt` |
| Step 11B | residual split 補正、固定分割15 rate=0.50 | 939,611,746.66 | 182 ms | 100/100 | 不採用 | 直前 best: 940,122,642.02。residual 更新が強すぎて平均悪化。ログ: `tools/out/step11b_residual_split_rate050.txt` |
| Step 11C | residual split を k>=200 から有効化 | 940,398,998.94 | 125 ms | 100/100 | 採用 | 直前 best: 940,122,642.02。序盤の residual ノイズを抑制して改善。ログ: `tools/out/step11c_residual_split_after200.txt` |
| Step 12A | bias decay 0.9995 | 941,368,288.68 | 139 ms | 100/100 | 採用 | 直前 best: 940,398,998.94。既存 bias を各クエリで弱く減衰。ログ: `tools/out/step12a_bias_decay_09995.txt` |
| Step 12B | bias beta schedule | 940,077,286.25 | 151 ms | 100/100 | 不採用 | 直前 best: 941,368,288.68。schedule 単独では平均悪化。ログ: `tools/out/step12b_bias_schedule.txt` |
| Step 12C | bias decay + schedule | 939,347,726.64 | 146 ms | 100/100 | 不採用 | 直前 best: 941,368,288.68。組み合わせると平均悪化。ログ: `tools/out/step12c_bias_decay_schedule.txt` |
| Step 13A | Dijkstra margin を後半だけ 8 に拡大 | 941,422,556.62 | 149 ms | 100/100 | 採用 | 直前 best: 941,368,288.68。`k>=800` の探索余地を拡大して微改善。ログ: `tools/out/step13a_dijkstra_margin_late8.txt` |
| Step 13B | Dijkstra パス長 cap | 941,435,675.65 | 133 ms | 100/100 | 採用 | 直前 best: 941,422,556.62。マンハッタン距離+extra 超過の Dijkstra 候補を除外。ログ: `tools/out/step13b_dijkstra_len_cap.txt` |
| Step 14 | 最終パラメータ整理・再評価 | 941,435,675.65 | 147 ms | 100/100 | final | 直前 best: 941,435,675.65。採用済み改善のみを残して再評価。ログ: `tools/out/step14_final.txt` |
| Step 15A | bias profile による軽量分割推定 | 940,960,130.84 | 126 ms | 100/100 | 不採用 | 直前 best: 941,435,675.65。bias profile で split を動かすと平均悪化。ログ: `tools/out/step15a_bias_profile_split.txt` |
| Step 15B | bias profile split を k>=500 から更新 | 941,143,578.28 | 129 ms | 100/100 | 不採用 | 直前 best: 941,435,675.65。後半開始でも平均悪化。ログ: `tools/out/step15b_bias_profile_split_after500.txt` |
| Step 15C | split を直接観測誤差で選択 | - | - | - | スキップ | Step 15A/15B が不採用のため実施せず。 |
| Step 16A | 60変数 H/V の periodic ridge refit | 945,993,482.63 | 129 ms | 100/100 | 採用 | 直前 best: 941,435,675.65。100クエリごとに H/V を ridge refit して 20% blend。ログ: `tools/out/step16a_ridge_refit_hv.txt` |
| Step 16B | H/V + residual の periodic ridge refit | 945,377,210.08 | 159 ms | 100/100 | 不採用 | 直前 best: 945,993,482.63。residual まで refit すると平均悪化。ログ: `tools/out/step16b_ridge_refit_hv_residual.txt` |
| Step 17A | model 更新後 residual で bias 更新 | 948,781,620.76 | 130 ms | 100/100 | 採用 | 直前 best: 945,993,482.63。大域モデル更新後の残差だけを bias に配ると改善。ログ: `tools/out/step17a_bias_after_model_update.txt` |
| Step 17B | count-aware bias update | 952,933,191.77 | 196 ms | 100/100 | 採用 | 直前 best: 948,781,620.76。通過回数の多い辺ほど bias 更新を弱めて改善。ログ: `tools/out/step17b_count_aware_bias.txt` |
| Step 18A | Dijkstra 候補の penalty 違いを複数追加 | 952,973,729.69 | 160 ms | 100/100 | 採用 | 直前 best: 952,933,191.77。step penalty 0/100/300 の Dijkstra 候補を追加して小幅改善。ログ: `tools/out/step18a_multi_penalty_dijkstra.txt` |
| Step 19 | 最終整理・再評価 | 952,973,729.69 | 181 ms | 100/100 | final | 直前 best: 952,973,729.69。採用済み改善のみを残して再評価。ログ: `tools/out/step19_final.txt` |

## AHC003 探索系実験結果

| Step | 内容 | Avg Score | Max Time | AC | 採否 | Commit |
| --- | --- | ---: | ---: | ---: | --- | --- |
| Step 20 baseline | 現 best solver 再評価 | 952,973,729.69 | 262 ms | 100/100 | baseline | HEAD `f620f8b`, code `a834243`; ログ: `tools/out/step20_baseline_recheck.txt` |
| Step 20A | count-based LCB Dijkstra 候補追加 | 952,973,729.69 | 168 ms | 100/100 | 不採用 | Avg が現 best と同値で改善なし。solver は baseline に戻した。ログ: `tools/out/step20a_count_lcb_candidate.txt` |
| Step 20B | LCB 候補に mean margin filter | 952,973,729.69 | 184 ms | 100/100 | 不採用 | Avg が現 best と同値で改善なし。LCB 候補だけ filter。ログ: `tools/out/step20b_lcb_margin_filter.txt` |
| Step 20C-A | LCB sweep A alpha=80/30, margin=400/180/60 | 952,973,729.69 | 168 ms | 100/100 | 不採用 | 現 best と同値で改善なし。ログ: `tools/out/step20c_lcb_sweep_A.txt` |
| Step 20C-B | LCB sweep B alpha=50/20, margin=300/120/40 | 952,973,729.69 | 166 ms | 100/100 | 不採用 | 現 best と同値で改善なし。ログ: `tools/out/step20c_lcb_sweep_B.txt` |
| Step 20C-C | LCB sweep C alpha=120/50, margin=500/220/80 | 952,973,729.69 | 172 ms | 100/100 | 不採用 | 現 best と同値で改善なし。ログ: `tools/out/step20c_lcb_sweep_C.txt` |
| Step 20C-D | LCB sweep D alpha=80/0, margin=300/0 | 952,973,729.69 | 170 ms | 100/100 | 不採用 | 現 best と同値で改善なし。ログ: `tools/out/step20c_lcb_sweep_D.txt` |
| Step 21A | 60変数 ridge posterior std 計算のみ | 952,973,729.69 | 169 ms | 100/100 | 採用 | code `27a7d5e`; 経路選択には未使用。ログ: `tools/out/step21a_posterior_std_compute_only.txt` |
| Step 21B | posterior LCB 候補選択 | 952,916,154.44 | 240 ms | 100/100 | 不採用 | Avg 悪化。solver は Step 21A に戻した。ログ: `tools/out/step21b_posterior_lcb_select.txt` |
| Step 21C | posterior edge LCB Dijkstra 候補追加 | 952,973,729.69 | 186 ms | 100/100 | 不採用 | 現 best と同値で改善なし。solver は Step 21A に戻した。ログ: `tools/out/step21c_posterior_edge_lcb_dijkstra.txt` |
| Step 22A | Thompson sampling Dijkstra 候補追加（対角近似1本） | 952,973,729.69 | 191 ms | 100/100 | 不採用 | 現 best と同値で改善なし。solver は Step 21A に戻した。ログ: `tools/out/step22a_thompson_candidate_diag.txt` |
| Step 22B-1 | Thompson sampling Dijkstra 候補 2本 | 952,973,729.69 | 184 ms | 100/100 | 不採用 | 現 best と同値で改善なし。ログ: `tools/out/step22b_thompson_2.txt` |
| Step 22B-2 | Thompson sampling Dijkstra 候補 4本 | 952,973,729.69 | 194 ms | 100/100 | 不採用 | 現 best と同値で改善なし。ログ: `tools/out/step22b_thompson_4.txt` |
| Step 23A | information gain 評価 | 952,946,839.77 | 196 ms | 100/100 | 不採用 | Avg 悪化。solver は Step 21A に戻した。ログ: `tools/out/step23a_information_gain_select.txt` |
| Step 23B | future VOI 近似（対角 W） | 952,847,720.24 | 191 ms | 100/100 | 不採用 | Avg 悪化。solver は Step 21A に戻した。ログ: `tools/out/step23b_future_voi.txt` |
| Step 24A | 探索 cutoff sweep 400/500/600 | - | - | - | スキップ | 採用済み探索選択がないため対象なし。Step 21A は compute-only。 |
| Step 24B | 探索候補の採用率制限 | - | - | - | スキップ | 採用済み探索候補がないため対象なし。 |
| Step 25 | 最終整理・再評価 | 952,973,729.69 | 177 ms | 100/100 | final | code `27a7d5e`; 採用済みは Step 21A の compute-only のみ。ログ: `tools/out/step25_final.txt` |
| Step 26A | split position simulated annealing | 952,848,267.06 | 207 ms | 100/100 | 不採用 | 直近500観測SSEを目的関数に100ターンごと300 proposalで split を探索。Avg 悪化のため solver は Step 21A に戻した。ログ: `tools/out/step26a_split_annealing_map.txt` |

## AHC003 Step 11-14 追加改善まとめ

### Step 14 時点の solver 概要

- 60 変数の `H[30], V[30]` を主モデルとして維持。
- 固定分割 15 の residual `HR[30][2], VR[30][2]` を追加し、`k>=200` から評価・更新に使用。
- residual 更新倍率は `0.25`、clip は `[-2500,2500]`。
- 個別辺 bias は `beta=1.00`, clip `[-2000,2000]` のまま、各クエリで `0.9995` decay。
- Dijkstra は `k<200` なし、`200<=k<500` margin 2、`500<=k<800` margin 5、`800<=k` margin 8。
- Dijkstra 候補はマンハッタン距離 + extra (`k<500:8`, else `16`) を超えたら除外。

### 追加で採用された改善一覧

- Step 11A: 固定 15 分割 residual split。
- Step 11C: residual split を `k>=200` から有効化。
- Step 12A: bias decay `0.9995`。
- Step 13A: Dijkstra margin を後半だけ 8 に拡大。
- Step 13B: Dijkstra パス長 cap。

### 追加で不採用だった改善一覧

- Step 11B: residual 更新倍率 `0.50`。
- Step 12B: bias beta schedule 単独。
- Step 12C: bias decay + schedule。

### Step 14 時点の 100 ケース結果

- 最終 100 ケース平均スコア: 941,435,675.65
- 最大実行時間: 147 ms
- AC 数: 100/100
- solver code commit: `169b8b5`
- 最終評価ログ: `tools/out/step14_final.txt`

## AHC003 最終まとめ

### 最終採用 solver の概要

- 60 変数の行列モデル: 横辺は行ごとの `H[30]`、縦辺は列ごとの `V[30]`。
- オンライン SGD 更新: `eta=0.70/0.40/0.16`, `lambda=5.0`。
- 100 クエリごとに過去観測から `H/V` を ridge refit し、20% blend。
- 候補生成: L 字 2 候補、全行 V-H-V、全列 H-V-H、矩形制限 Dijkstra。
- 遠回り抑制: `k<200:1000`, `k<500:300`, else `0`。
- 固定分割 15 の residual `HR[30][2], VR[30][2]` を `k>=200` から使用。
- 個別辺 bias: model 更新後の残差を使い、`beta=1.00`, clip `[-2000,2000]`, decay `0.9995`。
- bias 更新は通過回数に応じて `1/sqrt(1+count/8)` で減衰。
- Dijkstra は後半 margin 8、パス長 cap、step penalty 0/100/300 の複数候補を使用。
- 60 変数 ridge の posterior std を計算して保持するが、最終経路選択には使わない。

### 採用された改善一覧

- Step 1: 安定な L 字ベースライン。
- Step 2: `H[30], V[30]` の 60 変数 SGD。
- Step 3: 全行経由・全列経由候補。
- Step 4: 序盤の遠回り抑制 penalty。
- Step 5: 矩形制限 Dijkstra 候補。
- Step 9: 個別辺 bias。
- Step 10: `bias beta=1.00`、`eta=0.70/0.40/0.16`。
- Step 11A/11C: 固定 15 分割 residual と `k>=200` 有効化。
- Step 12A: bias decay `0.9995`。
- Step 13A/13B: 後半 Dijkstra margin 8 とパス長 cap。
- Step 16A: 60 変数 `H/V` の periodic ridge refit。
- Step 17A: model 更新後 residual で bias 更新。
- Step 17B: count-aware bias update。
- Step 18A: Dijkstra の step penalty 違いを複数候補化。
- Step 21A: 60 変数 ridge posterior std の compute-only 実装。

### 不採用だった改善一覧

- Step 6: err clip、eta 縮小、lambda=10。
- Step 7: 固定 15 分割の 120 変数モデル。
- Step 8: Step 7 不採用のためスキップ。
- Step 10: Dijkstra 開始タイミング変更、Dijkstra margin 3/7、detour penalty 無効、過大な `bias beta=2.00`、過大な `eta=1.00/0.60/0.24`。
- Step 11B: residual 更新倍率 `0.50`。
- Step 12B/12C: bias schedule 単独、bias decay + schedule。
- Step 15A/15B: bias profile による split 推定。
- Step 15C: Step 15A/15B 不採用のためスキップ。
- Step 16B: `H/V + residual` の periodic ridge refit。
- Step 20A/20B/20C: count-based LCB Dijkstra 候補と sweep。
- Step 21B/21C: posterior LCB 選択、posterior edge LCB Dijkstra。
- Step 22A/22B: Thompson sampling Dijkstra 候補。
- Step 23A/23B: information gain、future VOI 近似。
- Step 24A/24B: 探索系採用なしのためスキップ。

### 最終 100 ケース結果

- 最終 100 ケース平均スコア: 952,973,729.69
- 最大実行時間: 177 ms
- AC 数: 100/100
- 最終採用 solver code commit: `27a7d5e`
- 最終評価ログ: `tools/out/step25_final.txt`
