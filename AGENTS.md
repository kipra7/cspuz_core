# realtime 向け開発ルール

- この fork の main は semiexp/cspuz_core の main との同期専用。独自変更をコミットしたり、独自開発の PR を main に向けたりしない。
- 作業前に git status -sb と起点を確認する。独自 Wasm の変更は realtime から作業ブランチを切り、PR の宛先を kipra7/cspuz_core の realtime にする。Cloud の作業ブランチが main 起点なら、先に realtime の変更を取り込む。
- 本家更新時は両者の履歴を確認し、fork の main を本家 main に fast-forward で同期する。分岐している場合は上書きせず差分を調べる。同期した main を realtime 起点の作業ブランチにマージし、競合解決と回帰試験を経て realtime に取り込む。共有履歴の書き換えは避ける。

## 実装と確認

- 独自ルールは専用モジュールや明示的なオプションに分け、通常ルールと従来の URL の意味を保つ。Wasm の公開関数、メモリ管理、Board の JSON 形式を変える場合は利用側との互換性を検証する。
- git submodule update --init --recursive の後、変更した種目・機能の回帰テストを追加し、cargo test を実行する。Wasm は --no-default-features でビルドされる点に注意する。
- realtimepuz の docs/wasm.md に従い、同リポジトリで ./scripts/build-wasm.sh local ../cspuz_core と WASM_VARIANT=local node --test test/solver.test.mjs を実行する。描画・入力への影響があれば独自版の UI でも検証する。
- PR に例題 URL、期待する確定部分、互換性、実行結果、未検証の項目を記録する。realtimepuz への採用は別の変更で、マージ後のコミットを固定する。生成物やローカルの Cargo.lock はコミットしない。

- 採用した高速化、唯一解判定・部分求解の検討事項、追加の回帰試験は [リアルタイム求解の方針](docs/realtime.md) を参照する。
