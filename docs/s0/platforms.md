# S0: Windows・Linux 対応の実態（公式の文書などで確認。2026-12-15）

当面は macOS のみ（Q9）。将来の Windows・Linux 版に備えて、候補ごとの対応の実態を確かめた。**実機（Windows・Linux）での確認はしていない**。

| 観点 | Tauri 2 | GPUI（gpui-pre・GPUI Kit） |
|---|---|---|
| 描画の仕組み | OS の WebView: macOS は WKWebView（OS と一緒に更新）、Windows は WebView2（Chromium 系。自分で更新。Windows 11 は同梱、10 は 1803 以降に同梱、古い版は Tauri のインストーラが入れる）、Linux は WebKitGTK（webkit2gtk-4.1。版は配布元しだい）[1][2] | 自前の GPU 描画: macOS は Metal（文字の描画に `font-kit`）、Windows は Win32＋DirectWrite、Linux・FreeBSD は Wayland／X11 [3][4] |
| 公式の位置づけ | 安定版（2.x）。Windows・Linux・macOS・iOS・Android の公式の前提条件の手順がある [1] | 「Zed の開発に合わせて活発に開発中で 1.0 前。版の間で破壊的な変更が頻繁にある」[3]。2026-12-09 に GPUI は別のリポジトリ（zed-industries/gpui）へ移った [5]。GPUI Kit は crates.io の `gpui-pre`（Zed のスナップショット）を `=` で固定し、毎週のように MINOR が上がる（knowledge-base「GPUI Kitの部品と採用判断」） |
| 画面のコードの共通化 | 画面（HTML・CSS・JS）は3つの OS で同じ。差は WebView の版の違い（Linux の WebKitGTK は配布元しだいで古いことがある [2]） | 画面の Rust のコードは共通。OS の層は GPUI が持つ |
| 日本語入力（IME） | 各 OS の WebView の入力の仕組みに任せる（WebView2＝Chromium、WebKitGTK＝GTK の入力方式）。**Windows・Linux での実際の変換は未確認** | Linux は X11 の XIM [6]・Wayland の text-input-v3 [7] に対応した。ただし X11 の中国語入力が長時間で効かなくなる不具合の修正が未マージ（2026-10 時点）[8] など、CJK の入力の不具合の報告が続いている [9]。**macOS を含め、この試作での実際の変換は未確認**（docs/s0/user-check.md） |
| Linux の描画の速さ | Tauri の保守者が「WebKitGTK は版ごとに不安定になっており、良い Linux 対応がすぐ要るなら（Linux については）100% は勧められない」と書いている（2024-01、公式の文書ではなく議論の場での発言）[10]。Chromium（CEF）の WebView は予定のみで時期は未定 [10] | Zed 自体が Linux・Windows で配布されている（GPUI の実地の運用がある）。速さはこのプロジェクトでは未計測 |
| ビルドの前提 | Windows: Microsoft C++ Build Tools と WebView2。Linux: `libwebkit2gtk-4.1-dev` ほか [1] | Windows: MSVC の C++ ビルドツールと Windows SDK。Linux: 使う窓の仕組み（Wayland／X11）の開発用パッケージとグラフィックのドライバー [4] |
| CI（コアの試験） | どちらを選んでもコア・CLI・プラットフォーム層は GUI に依存しないので、Linux・Windows のランナーで回せる（[.github/workflows/core-tests.yml](../../.github/workflows/core-tests.yml)） | 同左 |

## 判断への効き方（AI の判断。推測を含む）

- Windows: どちらも成り立つ見込み。Tauri は WebView2（Chromium）で、macOS の WebKit との描画の差だけを気にすればよい。
- Linux: Tauri の弱点（WebKitGTK の速さ・安定性）が最大の懸念。タイムラインは仮想化した SVG で、1フレームに描く要素は数百に抑えてある（[../measurements.md](../measurements.md)）ので、重い WebGL・動画のアプリより影響は小さい見込み（推測。未計測）。Linux 版を作ると決めた時点（S13 以降）で、Linux の実機で同じ自動の操作を流して測る。描き方は Canvas 版にも切り替えられる（同じ描く命令の列）。
- GPUI は描画の速さ・メモリで有利だが、1.0 前の破壊的変更と週ごとの追従、IME の不具合の報告、ビルドの重さ（クリーンのビルドの CPU 時間が Tauri の約 2.6 倍）を将来の Windows・Linux 版まで抱えることになる。

## 出典

1. Tauri 2「Prerequisites」 https://v2.tauri.app/start/prerequisites/
2. Tauri 2「Webview Versions」 https://v2.tauri.app/reference/webview-versions/
3. GPUI の README（zed-industries/zed の crates/gpui） https://github.com/zed-industries/zed/blob/main/crates/gpui/README.md
4. GPUI「Installation」 https://github.com/zed-industries/gpui/blob/main/docs/src/installation.md
5. zed-industries/zed のコミット 2b464f8「gpui: Use GPUI from the zed-industries/gpui repository」（2026-12-09） https://github.com/zed-industries/zed/commit/2b464f8cac9596dbcd4179fdca4b08b61b1c5040
6. Zed PR #11657「x11: Add XIM support」（2024-05 マージ） https://github.com/zed-industries/zed/pull/11657
7. Zed PR #11712「Wayland: Implement text_input_v3 and xkb compose」（2024-05 マージ） https://github.com/zed-industries/zed/pull/11712
8. Zed PR #60589「gpui_linux: Fix Chinese IME failing after long runtime on Linux X11」（2026-10 時点で未マージ） https://github.com/zed-industries/zed/pull/60589
9. Zed issue #54959「Linux X11: Chinese input with Fcitx5 fails in Zed while working in other apps」 https://github.com/zed-industries/zed/issues/54959
10. tauri-apps discussion #8524（保守者 FabianLars の発言、2024-01-02） https://github.com/orgs/tauri-apps/discussions/8524
