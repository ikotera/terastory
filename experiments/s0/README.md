# S0 の候補の試作（計測用。PLAN §1.3・docs/steps/S0.md）

S0 で比べた2つの候補の「最小のタイムライン」。どちらも同じ生成データ（`terastory gen-sample`。人物 50・1,991 行・写像 3,000）を
コア（`crates/terastory-core`）で読み込み・配置して描く。v0.4.3 から生成データの既定は現実的な写像の分布（Realistic）になり、
S0 の計測と同じ一様に近い分布は `gen-sample --stress`（人物の出来事を 1,600 に増やしたので約 2,000 行）。
`tauri/` には v0.4.3 で縦横の軸の切り替えと写像の帯（R-052・R-053。[docs/ui-mapping-visibility.md](../../docs/ui-mapping-visibility.md)）を入れた（GPUI は v0.4.2 のまま。コアの写像の型が変わったのでビルドは未確認）。計測の手順は [docs/s0/procedure.md](../../docs/s0/procedure.md)、
結果は [docs/measurements.md](../../docs/measurements.md)。

| フォルダ | 候補 | 描き方 | 残す理由 |
|---|---|---|---|
| `tauri/` | Tauri 2（採用） | `TERASTORY_RENDER=svg`（見えている範囲だけの SVG。要素を使い回す）・`svgfull`（全部の行を SVG に描き、縦は transform だけ動かす）・`canvas`（Canvas 2D）・`empty` | S2 のタイムラインの元にする（`ui/timeline.js` の描く命令の列・当たり判定・ドラッグ・ポップアップ）。再計測の比較の基準 |
| `gpui/` | GPUI（GPUI Kit 0.13＝gpui-pre 0.3.16。不採用） | 1つの `canvas` に四角・線・点線のパス・整形した文字を描く。ポップアップは GPUI Kit の Input・Textarea | 将来 Windows・Linux 版や性能の問題で見直すときの比較の基準（同じデータ・同じ自動操作で測り直せる）。利用者に日本語入力を試してもらう（docs/s0/user-check.md） |

- どちらも本体のワークスペースの外（各フォルダに `[workspace]`）。本体の `cargo test` には入らない。
- ビルドの成果物はリポジトリに置かない（`CARGO_TARGET_DIR` をスクラッチに向ける。`target/` は無視）。窓のアイコン（Tauri）は `build.rs` が生成する。
- `gpui/` は Rust 1.100.1 に固定（`rust-toolchain.toml`。gpui-pre が 1.96 では未安定の API を使うため）。
- 計測用の `[profile.release]` は LTO なし・`codegen-units = 16`（最適化は opt-level 3 で本番と同じ。バイナリは本番より大きめ）。

## ビルドと起動（ビルド・テスト用 .app は Actions。手元は対象を絞った軽い確認だけ）

利用者のテスト用の .app（Tauri。例題データ同梱）は Actions の `test-build.yml`（手動）が組み立て、プレリリース `s0-test` に添付する（手順は [docs/s0/user-check.md](../../docs/s0/user-check.md)）。以下は計測を取り直すときだけ手元で行う（重いビルドは build-queue の順番待ちに従う）。

```bash
# 生成データ（スクラッチへ。Stress は --stress）
cargo run -q -p terastory-cli -- gen-sample "$TMPDIR/terastory-s0/sample.terastory"
cargo run -q -p terastory-cli -- gen-sample --stress "$TMPDIR/terastory-s0/sample-stress.terastory"

# Tauri（7〜8 分。2回目以降は 1 分前後）
(cd experiments/s0/tauri && CARGO_TARGET_DIR="$TMPDIR/terastory-s0/target-tauri" cargo build --release)
# GPUI（10 分以上）
(cd experiments/s0/gpui && CARGO_TARGET_DIR="$TMPDIR/terastory-s0/target-gpui" cargo build --release)
```

起動のしかたと、利用者に試してもらう点は [docs/s0/user-check.md](../../docs/s0/user-check.md)。
