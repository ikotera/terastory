# 依存とライセンスのメモ（PLAN §8.6 の補足）

本体は MIT OR Apache-2.0。依存を足すときは、理由とバイナリ・メモリへの影響、ライセンスをここに書く。配布物の `THIRD_PARTY_NOTICES.md` は配布の段階（S13）で依存の一覧から生成する。

## S0（v0.4.0）時点の本体のワークスペース（`cargo metadata`、381 パッケージ。macOS 以外向けのものを含む）

| 依存 | 版 | ライセンス | 使う所・理由 |
|---|---|---|---|
| tauri・tauri-build（wry 0.58・tao 0.38 を含む） | 2.13.1・2.8.1 | Apache-2.0 OR MIT（tao は Apache-2.0） | GUI（S0 で確定。§1.3） |
| serde・serde_json | 1 | MIT OR Apache-2.0 | 作品の JSON（Q26）、IPC |

推移的な依存のライセンスの内訳: MIT／Apache-2.0 の組み合わせが大半。注意が要るもの:

| ライセンス | クレート | 扱い |
|---|---|---|
| MPL-2.0 | cssparser・cssparser-macros・selectors・dtoa-short・option-ext（Tauri のビルド時・設定の処理の依存） | ファイル単位の弱いコピーレフト。改変しなければ、配布時に出典とライセンスの表示で足りる見込み（推測。S13 で THIRD_PARTY_NOTICES に載せる） |
| Unicode-3.0 | icu_*・zerovec・yoke・tinystr 等（URL の国際化ドメインの処理） | 表示の義務のみ |
| BSD-3-Clause | brotli・alloc-stdlib 等（Tauri の画面の埋め込みの圧縮） | 表示の義務のみ |
| LGPL-2.1-or-later を含む選択肢 | r-efi（MIT／Apache-2.0 も選べる。UEFI 向けで macOS では使わない） | MIT か Apache-2.0 を選ぶ |

GPL の依存は無い（`cargo metadata` の license で確認。2026-12-15）。

## S0 の試作（experiments/s0。本体の配布物には入らない）

| 依存 | 版 | ライセンス | 備考 |
|---|---|---|---|
| tauri（試作）・objc2・block2・objc2-web-kit 等 | 2.13.0・0.6・0.3 | Apache-2.0 OR MIT・MIT | 画面ロック中でも WebView を撮る（teraviewer から流用） |
| gpui-kit（gpui-pre 0.3.16・gpui-component・gpui-base） | =0.13.0 | Apache-2.0 | GPUI の試作。Zed の editor・terminal は GPL-3.0 なので取り込まない（knowledge-base「GPUI Kitの部品と採用判断」） |
