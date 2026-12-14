# データモデルの詳細: 縦の時間軸・audience と stage の分離・写像（v0.3.3。S1 で確定）

PLAN §4.2 の詳細。要望は R-035〜R-038（二層・写像・順番）と R-039〜R-051（縦の時間軸・列の構成・Scene/Shot・FS/PO・編集・配色・保存・AI）。まどか☆マギカの試作（[design/ui-candidates/madoka/13-audience-stage.html](../design/ui-candidates/madoka/13-audience-stage.html)、試作 v0.4。横の時間軸のまま。縦への作り直しは S0・S2）で見た目を確かめる。問題点との対応は [complex-timeline-problems.md](complex-timeline-problems.md)。

「確定」は利用者の要望か指揮役の決めた設計。「提案」「AI の解釈」は AI の推奨で、利用者の確認を待つ（違えば戻す）。

## 1. 画面の座標と列の構成（R-039・R-040。確定）

- **時間は上から下へ流れる**。行＝時間上の位置（項目）、列＝層・人物。タイムラインは縦にスクロールする。旧設計（v0.3.2 まで）は横の時間軸（旧 R-003・R-004）で、これを改訂した。
- 列は左から次の順（人物の列の並びは利用者が変えられる）:

| # | 列 | 層 | 内容（タイムラインにはタイトルだけ。詳細はポップアップ。R-043） |
|---|---|---|---|
| 1 | **Acts / Chapters / Scenes** | Audience | 区切りの入れ子（Act ⊃ Chapter ⊃ Scene）。Scene は「崩れた町の夢」「校舎屋上での会話」のようにタイトルで場面を表し、詳細に背景・情景を書く。Scene は含む Shot の行にまたがる帯 |
| 2 | **Shots** | Audience | 観客が観察する出来事・相互作用の最小単位。A 番号を持つ（順序の単位）。FS／PO ノード（紫）が付く |
| 3 | **Understanding** | Audience | 観客の理解（誤解・疑問・開示・サプライズ・劇的アイロニー・反応）。FS／PO ノードが付く |
| 4 | **Mapping** | 中央 | 写像（stage → audience）の経路と、相違の説明を書くテキストボックス |
| 5 | **World** | Stage | 世界全体の出来事（魔法のルールの成立、世界の改変 等） |
| 6〜 | **Characters**（人物ごとに1列） | Stage | 各人物の出来事・相互作用の端点・知識・登場／退場。人物の色で描く |

- 左側（1〜3）が観客に見えること、右側（5〜）が物語世界で起こること。旧「Foreshadowing の行」「読者」「ナレーション」の列は無い（R-042）。

## 2. 二つの層

| 層 | 何を記載するか | 物語論の用語 | 持つもの |
|---|---|---|---|
| **Stage** | 物語世界で実際に起こること | fabula | World・人物の列の出来事、相互作用（人物の列の間の**横**のエッジ）、世界線、人物の知識、真の関係の履歴、法則の事実 |
| **Audience** | 観客が観察することだけ | syuzhet／discourse | Act・Chapter・Scene（区切り）、Shot、Understanding、観客から見える関係 |

- 項目の「見かけ」は Audience、「真」は Stage に書き、その差は写像に書く（同じ事実を二重に書かない）。
- **人物ごとの見え方はテキストで表現する（R-049。Q23 決定）**: 「ほむらから見たまどか」のような人物ごとの見え方は、写像の仕組みで持たず、項目（人物の列の項目・Understanding の項目）の詳細のテキストに書く。型は増やさない。

## 3. 型（コアの Rust 型の素案）

すべての実体は不変の ID を持ち（短い乱数の文字列。参照は ID）、順序は ID と別の順序キーで持つ（§5）。

### 3.1 Audience 側

| 型 | 主な項目 | 備考 |
|---|---|---|
| Division（区切り） | `id, level: act\|chapter\|scene, title, body（背景・情景。scene）, parent: Division ID（入れ子）, pov: 人物 ID（任意。scene）, order key` | Act ⊃ Chapter ⊃ Scene の入れ子。含む Shot の範囲は Shot の `scene` 参照から導く（範囲を二重に持たない）。旧 Division の話数（volume・episode）は act／chapter の名前で表す |
| Shot | `id, akey, title, body, scene: Division(scene) ID, kind: interaction\|event\|narration, pov（任意）` | 相互作用や出来事の**最小単位**（R-041）。**A 番号は Shot の順序キーから導く**。写像の audience 側の端点になる |
| Understanding | `id, akey, title, body, kind: misunderstanding\|question\|disclosure\|surprise\|dramatic_irony\|reaction, shot: 位置を決める Shot（任意）` | 観客の理解。`reaction` は stage に写像が無くてよい。位置は自分の `akey`（Shot と同じ順序軸）で決める |
| ForeshadowPair（伏線・回収の対） | `id, number: n, setup: 項目参照, payoff: 項目参照（0＝未回収）, concealed: bool, title, body` | 表示は **FS<n>**（張る）と **PO<n>**（回収）の紫のノードで、**Shot・Understanding の列に置き、エッジは描かない**（R-042）。端点は Shot または Understanding の項目。番号 n は対の呼び名で、A/S 番号とは別（並べ替えでも変わらない。再採番は利用者の操作） |
| StructureBand（構造の帯） | `id, scheme: ki-sho-ten-ketsu\|three-act\|…, title, from: Shot, to: Shot` | 起承転結・三幕。帯は Acts/Chapters/Scenes の列に重ねるか専用の細い帯にするかは S2 で試作して決める |
| ObservedRelation | `id, at: Shot, from, to, type, label, truth（任意）` | 「観客から見える関係図」の元 |

### 3.2 Stage 側

| 型 | 主な項目 | 備考 |
|---|---|---|
| StageItem | `id, skey, lane: 人物 ID\|World, world: World ID, kind: event\|interaction\|knowledge\|relation_change\|…, title, body, from, to（interaction）, relation_type（テキスト扱い。§6）` | S 番号は `skey` から導く。**相互作用 interaction は from の人物列と to の人物列にノードを置き、その間に横のオレンジのエッジを引く**（R-005 を改訂）。ノードは人物の色（World の項目は中立色） |
| World（世界線） | `id, name, kind: main\|loop\|rewritten\|dream\|…, parent, branch_at` | 継承関係つき。選んだ世界線とその継承元（分岐点まで）の項目だけをその世界線の事実とする（P2・P3・P7）。Q9 以降の拡張 |
| Character・Entity | 人物は `id, name, aliases[], color, group, notes, column order（列の順序キー）`。実体 `Entity { character, world, appears, exits[] }` | 登場・退場（ライフライン）は実体ごと（P2）。変身・群れ（P6・P11）は S9 |
| Knowledge・Fact | `Knowledge { id, holder: 人物, fact, state, at, resolves }`、`Fact { id, statement, true_in_story }` | 人物ごとの見え方（R-049）は Knowledge の型を増やさず、テキストで書く。state の語彙は残す（整合チェック用） |
| RelationChange・RelationType | 真の関係の変化（有向・時刻つき）と作品ごとの語彙 | 関係図の元。関係の種類の**色分けはしない**（§6。関係図の配色は Q25） |
| MapNode・MapEdge | マップ（テーマ・シンボル・法則）。法則の事実は Stage、`disclosed_at` は Audience 側の情報 | |

### 3.3 写像（Mapping）

| 項目 | 内容 |
|---|---|
| 型 | `Mapping { id, stage: StageItem（または Knowledge・RelationChange）の ID, audience: Shot または Understanding の ID, kind, note }`。1本＝1対1、多対多は複数本 |
| 描き方 | stage のノード（World・人物の列）から **Mapping 列**を通って audience の項目へ。**Understanding への写像＝ブルーの点線、Shots への写像＝グレーの点線**（R-045）。色は終点の列で決まり、kind では決まらない |
| kind | `same／appearance／misread／hidden／reveal／irony` を**データとして残す**（整合チェック・書き出し・AI への入力に使う）が、**色・線種では区別しない**。種類と相違の説明は、Mapping 列のテキストボックス（タイトル＝短い説明、詳細＝kind と相違の説明）に書く |
| 順序の反転 | 保存せず導出（§7）。印は色でなく形（小さな ⇅）で示す |
| 未写像 | Stage の項目に写像が無い＝「描かれない出来事」、Audience 側にも写像の無い項目がある。**どんな項目も間接的な示唆を含め何らかの写像を持ちうる**（R-050）。したがって整合チェックの「未写像」は「書き忘れの候補」として出す（意図的な印 `unmapped_ok` は任意の抑止として残す） |
| 情報の非対称 | Understanding の項目と Knowledge を結ぶ写像（kind `irony`）で表す。人物ごとの見え方は §2 のとおりテキスト |

## 4. Shot と Stage の出来事の対応（AI の解釈。仮決め。Q24）

利用者の文言は「shots は相互作用や出来事の最小単位を表し、エッジの起点や終点になる」。解釈が2つあり、**S0・S1 は A で進める。違えば戻す**。

- **A（AI の解釈・推奨）**: Shot は audience の観察の最小単位（見せ方の単位）で、写像の audience 側の終点。stage の出来事・相互作用は人物の列の項目で、相互作用のオレンジのエッジは人物の列の間に引く。Shot と stage の項目は **Mapping 列を介して 1対多／多対1**で対応する（1つの Shot が複数の stage 項目を見せることも、描かれない stage 項目もある）。
- **B**: Shot が audience と stage 共通の最小単位で、人物の列のノードは「その Shot の参加者の位置」。相互作用のエッジの起点・終点は Shot そのもの。Mapping 列は不要になる（写像が恒等）。audience と stage で順序が食い違う作品（回想・周回）を表せなくなる（R-036・R-037 と衝突）ので推奨しない。

## 5. 順番: 不変の ID と順序キー（R-051。Q22 決定）

- 画面の **A 番号**（Shot の順）と **S 番号**（stage の項目の順）は、利用者が並び替えや順序を管理するための番号で、**内部の ID とは独立**する。利用者から見ると「番号＝順序。並べ替えると番号が振り直される」。
- 内部は不変の ID と順序キー（分数・疎なキー）を持つ。番号を保存するか、順序キーから導くか（通し番号）は実装の詳細で S1 が決める。推奨は後者（挿入で他の項目の保存内容が変わらず git の差分が小さい）。画面で「A12」と呼んだものは並べ替えでずれる。固定の呼び名が要る対は FS／PO 番号を使う。
- 順序キーの再均衡（キーが長くなりすぎたとき）は取り消せる1コマンド。

## 6. 配色と記号（R-045。確定）

| 要素 | 表現 |
|---|---|
| Understanding への写像のエッジ | ブルーの点線 |
| Shots への写像のエッジ | グレーの点線 |
| キャラクターのノード | その人物の色 |
| 伏線（FS）・回収（PO）のノード | パープル（エッジは描かない。同じ番号のノードを選ぶと対を強調） |
| 相互作用のエッジ | オレンジ（人物の列の間の横の線）。ラベルはタイトルのみ |

- 特性・分類（写像の kind、関係の種類、状態の種類）は色・線種でなく**テキストボックス**に書く。データとしての種類は残す。
- 関係図（旧 UI1）の配色は未決（Q25）。タイムラインの上の配色を関係図に広げるかを確認する。

## 7. 並べ替え（Order by: Audience / Stage）の配置規則（確定。純関数としてコアに置く）

縦になっても規則は同じで、「列」を「行（時間位置）」に読み替える。入力: Audience の Shot・Understanding の列（A 順）、Stage の項目の列（S 順）、写像の集合、主の層。出力: 各項目の行番号。

1. 主の項目を番号順に行 1, 2, 3, … へ置く。
2. 従の項目で写像先に主の項目を持つものは、写像先の主の項目のうち最も早い行に揃える。二つ目以降の写像先へのエッジは斜め。
3. 同じ行に従の項目が複数あるときは、番号順に最初の1つをその行に、残りは直後に行を足して置く。
4. 写像の無い従の項目は、自分の番号の直前の従の項目の行の後ろに新しい行を足す（先頭なら行 1 の前）。
5. 従の側では、行の順に見ると番号が飛ぶ。その飛びが順番の差を示す。
6. Act・Chapter・Scene の帯は Shot の行から、世界線の帯は Stage の項目から行ごとに決める。
7. 決定性: 同じ入力から同じ配置（同順位は ID）。単体テスト: 写像なし／一致のみ／反転／1対多・多対1／未写像の先頭・末尾・連続／主の切り替え。

**行の並べ替え（R-044）**: 画面で行をドラッグすると、主の側の項目の順序キーを変える（主が Audience なら Shot、Stage なら stage の項目。従の項目は写像先に追従する）。人物の列のドラッグは、人物の列の順序キーを変えるだけで物語の順序には影響しない。取り消せる1コマンド。

反転の検出: 写像 (a₁, s₁)・(a₂, s₂) で a₁ < a₂ かつ s₁ > s₂ となる組を反転とし、関わるエッジに印を付ける（O(m log m)）。

## 8. 時点カーソル

- カーソルは行を選ぶ。その行までの観客の時点（A 番号）と物語の時点（S 番号）を求める。案 1（その行または上で最も近い行にある項目の番号）と案 2（その行までに現れた項目の最大番号）は未決（S5 で試作の両方を比べて決める）。
- 関係図は Stage（真の関係。S の時点）と Audience（観客から見える関係。A の時点）を切り替える。マップの法則は観客の時点で未開示なら区別する。

## 9. 整合チェック（追加分）

| 検査 | 内容 |
|---|---|
| 未写像の stage の項目（書き忘れの候補） | 観客に写像されない stage の項目。間接的な示唆も写像なので、候補として出し、`unmapped_ok` で抑止できる |
| 写像の無い audience の項目 | Understanding の `reaction` 以外で写像の無い項目 |
| 相違の説明なし | `same` 以外の写像で note が空 |
| 反転の確認 | 反転しているが kind が `same` のまま |
| 開示が隠すより前 | `reveal` の A 番号が対応する `hidden` より小さい |
| FS／PO の対 | PO の A 番号が FS より小さい／対の片方が無い（未回収は警告）／番号の重複 |
| 世界線・実体 | 退場した実体が後の S 番号に現れる（P2） |

## 10. 保存形式への影響

[storage-format.md](storage-format.md)。`audience.json`（Division・Shot・Understanding・ForeshadowPair・StructureBand・ObservedRelation）、`stage.json`、`mapping.json`、`characters.json`（列の順序キーを含む）、`map.json`、`relations.json`、`view.json`。**保存→読み込みの往復で完全に一致**する（R-046。S1・S3 の単体テスト）。

## 11. 例（まどか☆マギカ。要約のみ）

- 第1〜9話でほむらがまどかに敵対的に見える Shot（A）— 真は「まどかを守るための行動」（S: 周回の出来事）。写像 kind は `appearance`、Mapping 列のテキストに「観客には敵対に見えるが、実際は守護」。
- 第10話の回想（Shot の後ろの方）— S では本編より前の周回の出来事。A と S の順が反転し、印が付く。Order by: Stage にすると回想が S の順の位置に移る。
- 先輩役の急死（A12 にあたる、間接的に重苦しく描かれる場面）は、stage の出来事（S27 にあたる）への写像を持つ。描かれない周回（S17）は、会話で多数回のループを匂わせる audience の項目（Understanding または Shot）から写像される（R-050。例題データでは両方の写像を足す）。
