# S0: 利用者に試してもらう項目（自動では確かめられないもの）

v0.4.3 で「縦横の軸の切り替え」と「写像の線の見せ方」を入れた（R-052・R-053）。下の「v0.4.3 で見る点」を先に試してほしい。背景と、まだ入れていない候補（選んでほしいもの）は [../ui-mapping-visibility.md](../ui-mapping-visibility.md)。

日本語入力（IME）の実際の変換、手でのドラッグ・トラックパッドのスクロールの感触は、合成の操作を送らない方針（利用者が Mac を使っている前提）のため自動では確かめていない。
Tauri 2 の試作を試して、結果（OK／気になる点）をチャットか WISHLIST.md に書いてほしい。採用は Tauri 2（[../measurements.md](../measurements.md)）だが、ここで問題が出れば見直す。

## 準備（1回だけ。手元でのビルドは不要。GitHub Actions で組み立てた .app を落とす）

1. 次の URL から zip を落とす（ログイン不要）。
   - ダウンロード: https://github.com/ikotera/terastory/releases/download/s0-test/terastory-s0-tauri-macos-arm64.zip
   - ページ: https://github.com/ikotera/terastory/releases/tag/s0-test （プレリリース「テスト用・未署名」）
2. ダウンロードした zip をダブルクリックして展開する（`terastory-s0-tauri.app` ができる）。例題データ（人物 50・約 2,000 の時間位置・写像 3,000。Realistic と Stress の2種）は .app に同梱してあり、環境変数やコマンドは要らない。以前の版の .app があれば、ゴミ箱へ入れてから展開する。
3. 未署名（アドホック署名のみ）なので、そのままでは macOS が開くのを止める。次のどちらかで開く。
   - Terminal で、展開した .app に隔離の属性を外す: `xattr -dr com.apple.quarantine ~/Downloads/terastory-s0-tauri.app` を実行してから、ダブルクリックで開く（置き場所が違うときはパスを合わせる）。
   - または Finder で .app を右クリック →「開く」。止められたら「システム設定 → プライバシーとセキュリティ」を開き、下の方の「このまま開く」を押す。
4. 窓が前面に出る。自動では閉じない（⌘Q で終了）。右上に `v0.4.3` と出ていれば新しい版。

## v0.4.3 で見る点（軸の切り替えと写像の帯）

窓の上のツールバー: `Layout`（Vertical／Horizontal。既定は Horizontal）、`Mappings`（Differences／Selection／All。既定は Differences）、`Sample`（Realistic／Stress。既定は Realistic）。

| # | 操作 | 見る点 |
|---|---|---|
| A1 | そのまま（Horizontal） | 時間が左→右、上に Acts/Chapters/Scenes・Shots・Understanding・Mapping の帯、その下に World と人物が並ぶか。1画面に何人入るか（約 23 人の想定）。相互作用（縦のオレンジの線）が以前より追いやすいか |
| A2 | `Layout` の Vertical／Horizontal を押す、または ⌘⇧L | 向きが入れ替わるか。項目を選んでから切り替えると、その項目が画面の中に残るか |
| A3 | 上下・左右にスクロール（両方の向きで） | レーン名と、Audience の3つと Mapping の帯が固定されたままか |
| A4 | `Mappings: Differences` で Mapping の帯を見る | 同じ時間位置に揃った写像は短い印（数）だけで、線はずれているもの・same 以外のものだけか。線が帯の外（World・人物の上）に出ていないか。種類の文字が消えているか |
| A5 | 帯の線や、Stage の項目（人物のノード）にマウスを乗せる | 線が太く濃くなり、両端の項目に枠が付き、項目と帯をつなぐ誘導線が出るか。乗せた時間位置に薄い帯が出るか |
| A6 | 帯の線をクリック | ポップアップに Audience・Stage の項目名、`Kind`（種類）、Details（説明）が出て、変えて Save できるか |
| A7 | `Mappings` を Selection・All に変える | Selection は乗せた・選んだ項目の写像だけ、All は全部が薄く出るか。どれが一番使いやすいか |
| A8 | `Sample` を Stress に変える | 写像先が散らばった（負荷用の）データに切り替わるか。Differences でも線が多いが、帯の外に出ないか |
| A9 | 両方の向きで、行（Shots の項目を時間の方向へ）と人物のレーン（名前をレーンの方向へ）をドラッグ、Add/Delete | v0.4.2 と同じように動くか |

## 試す（描き方は仮想化した SVG。採用した方式）

- 窓の上の選択欄で `SVG (virtualized)`（既定）・`Canvas`・`SVG (full)` を切り替えられる（見た目は同じ。切り替えると読み込み直す）。
- GPUI の試作は不採用のため、利用者テストの対象外。

## 見る点

| # | 操作 | 見る点 |
|---|---|---|
| 1 | Shots の項目をクリック → ポップアップの Title で日本語を入力（例: 「こうしゃおくじょう」→ 変換） | 変換中の下線が出るか。候補の窓が入力位置の近くに出るか。変換の確定の Enter でポップアップが**閉じない**か（確定だけ）。確定後の Enter で保存されて閉じ、表のタイトルが変わるか |
| 2 | Details に複数行の日本語を入力（Enter で改行、変換中の Enter は確定） | 改行と変換の確定が混ざらないか。⌘Enter で保存できるか |
| 3 | 変換中に Esc | 変換だけが取り消され、ポップアップは閉じないか（Esc をもう一度押すと閉じる） |
| 4 | トラックパッドで上下・左右にスクロール | 引っかかり・遅れ。レーン名と、Audience の3つと Mapping の帯が固定されたままか。慣性スクロールの自然さ |
| 5 | Shots の項目をつかんで時間の方向（Horizontal は左右、Vertical は上下）にドラッグ → 離す | 青い仮の位置と挿入位置の線が指に付いてくるか。離すと移るか |
| 6 | 人物のレーンの名前（色の点と名前）をレーンの方向（Horizontal は上下、Vertical は左右）にドラッグ → 離す | 同上（レーン） |
| 7 | 項目を選んで Add Row／Delete Row、見出しを選んで Add Character／Delete Character | 行・列が増減するか |
| 8 | 文字の見た目 | 日本語・絵文字（🌸）・「𠮷」が豆腐（□）にならないか。長いタイトルが「…」で切れるか。縦の中央に揃っているか |

## 結果の書き方（例）

```text
S0 確認: A1〜A9・1〜8 OK。ただし A7 は Selection が一番よい。4 は SVG (full) で少し重い。
```

## 後片付け

確認が済んだら、ダウンロードした zip と展開した `terastory-s0-tauri.app` をゴミ箱へ入れる（例題データは .app の中なので、ほかに残るものは無い）。
