# S0: 利用者に試してもらう項目（自動では確かめられないもの）

日本語入力（IME）の実際の変換、手でのドラッグ・トラックパッドのスクロールの感触は、合成の操作を送らない方針（利用者が Mac を使っている前提）のため自動では確かめていない。
両方の候補を試して、結果（OK／気になる点）をチャットか WISHLIST.md に書いてほしい。採用は Tauri 2（[../measurements.md](../measurements.md)）だが、ここで問題が出れば見直す。

## 準備（1回だけ。ビルドは 10〜40 分。build-queue の順番待ちに従う）

```bash
cd ~/Github/terastory
S0="$TMPDIR/terastory-s0"
cargo run -q -p terastory-cli -- gen-sample "$S0/sample.terastory"
(cd experiments/s0/tauri && CARGO_TARGET_DIR="$S0/target-tauri" cargo build --release)
(cd experiments/s0/gpui && CARGO_TARGET_DIR="$S0/target-gpui" cargo build --release)
```

`$TMPDIR` のスクラッチは使わない日が続くと消えることがある。消えていたら準備をやり直す。

## A. Tauri 2（採用。描き方は仮想化した SVG）

```bash
S0="$TMPDIR/terastory-s0"
TERASTORY_S0_DATA="$S0/sample.terastory" TERASTORY_RENDER=svg TERASTORY_QUIT_SECS=900 "$S0/target-tauri/release/s0-tauri"
```

- 窓は前面に出ずに開く（キーの入力を奪わない作り）。窓をクリックしてから試す。15 分で自動で閉じる。
- `TERASTORY_RENDER=canvas`（Canvas 版）・`svgfull`（全部を描く SVG 版）でも同じことを試せる（見た目は同じ）。

## B. GPUI（不採用。比較用）

```bash
S0="$TMPDIR/terastory-s0"
TERASTORY_S0_DATA="$S0/sample.terastory" TERASTORY_QUIT_SECS=900 "$S0/target-gpui/release/s0-gpui"
```

- スクロールバーは無い（S0 では作っていない）。トラックパッド・ホイールでスクロールする。

## 見る点（A・B 共通）

| # | 操作 | 見る点 |
|---|---|---|
| 1 | Shots の項目をクリック → ポップアップの Title で日本語を入力（例: 「こうしゃおくじょう」→ 変換） | 変換中の下線が出るか。候補の窓が入力位置の近くに出るか。変換の確定の Enter でポップアップが**閉じない**か（確定だけ）。確定後の Enter で保存されて閉じ、表のタイトルが変わるか |
| 2 | Details に複数行の日本語を入力（Enter で改行、変換中の Enter は確定） | 改行と変換の確定が混ざらないか。⌘Enter（A のみ）で保存できるか |
| 3 | 変換中に Esc | 変換だけが取り消され、ポップアップは閉じないか（A は Esc をもう一度押すと閉じる） |
| 4 | トラックパッドで上下・左右にスクロール | 引っかかり・遅れ。上の見出しの行と左の3列（Acts/Chapters/Scenes・Shots・Understanding）が固定されたままか。慣性スクロールの自然さ |
| 5 | Shots の項目をつかんで上下にドラッグ → 離す | 青い仮の行と挿入位置の線が指に付いてくるか。離すと行が移るか |
| 6 | 人物の列の見出し（色の点と名前）を左右にドラッグ → 離す | 同上（列） |
| 7 | 項目を選んで Add Row／Delete Row、見出しを選んで Add Character／Delete Character | 行・列が増減するか |
| 8 | 文字の見た目 | 日本語・絵文字（🌸）・「𠮷」が豆腐（□）にならないか。長いタイトルが「…」で切れるか。縦の中央に揃っているか |

## 結果の書き方（例）

```text
S0 確認: A は 1〜8 OK。B は 1 で候補の窓が左上に出る、4 は少し重い。
```
