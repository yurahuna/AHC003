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
