# 流用元と実装メモ（候補）

PLAN.md §8.6 から移した（PLAN のサイズ抑制のため）。

利用者の過去の自作アプリから、流用できそうな部品の**候補**。流用の前に、フレームワークの版の違いとライセンスを確かめる（未確認）。

| 対象 | 流用元の候補 | 備考 |
|---|---|---|
| タイムライン・関係図・マップの描画 | 試作 v0.2（`design/ui-candidates/deathnote-part1/10-integrated-editor.html`） | SVG の描画と連動の論理。製品では仮想化と `textContent` での描画に直す |
| Tauri 2 の画面の骨格（素の JavaScript）、文言の辞書（Rust と JS で共有する JSON）、JS の単体テストの仕組み、計測と画面の撮影のスクリプト、`.app` の組み立て、Actions | `~/Github/teraviewer`（`ui/`・`ui/strings/`・`scripts/js_tests/`・`scripts/measure_app.py`・`scripts/bundle.sh`・`.github/workflows/build-macos.yml`） | Tauri を選んだ場合の第一候補 |
| Tauri の画面の状態のファイル保存、補助ウィンドウ | `~/Github/personal-assistant`（`native/apps/pa-tauri` 等） | knowledge-base の `03_Atomic-notes/Tauriの画面状態のファイル保存.md` |
| GPUI の部品（一覧・エディタ）、計測の仕組み | `~/Github/teraclaw`、`~/Github/_external/gpui-component` | GPUI を選んだ場合。GPL-3.0 の部品に注意（knowledge-base の `GPUI Kitの部品と採用判断`） |
| 取り消しの記録・計画 → プレビュー → 実行の型 | `~/Github/file-classifier` | 取り消しの設計の参考（`03_Atomic-notes/キャンセル可能なバッチ処理.md`） |
