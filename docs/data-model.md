# データモデルの詳細: audience と stage の分離と写像（v0.3.2。S1 で確定）

PLAN §4.2 の詳細。要望は R-035〜R-038。まどか☆マギカの試作（[design/ui-candidates/madoka/13-audience-stage.html](../design/ui-candidates/madoka/13-audience-stage.html)、試作 v0.4）で見た目を確かめる。問題点との対応は [complex-timeline-problems.md](complex-timeline-problems.md)。

「確定」と書いたものは利用者の要望か指揮役の決めた設計。「提案」は AI の推奨で、利用者の確認を待つ。

## 1. 二つの層

| 層 | 何を記載するか | 物語論の用語 | 持つもの |
|---|---|---|---|
| **Stage** | 物語世界で実際に起こること | fabula（物語内容） | 人物のレーン、人物間の相互作用（縦のエッジ）、出来事、世界全体の出来事の行（World）、世界線（World line）、人物の知識、真の関係の履歴、法則（マップ）の事実 |
| **Audience** | 観客（読者・視聴者）が観察すること**だけ** | syuzhet／discourse（語り） | 行は Scenes・Understanding・Foreshadowing の3つ。話数・章・起承転結の区切り。観客から見える関係 |

- 旧設計の「読者」「ナレーション」の行は Audience に吸収する。ナレーションの内容は、観客に見せられる場面（Scenes）に入る。視点人物（POV）は Scenes の属性で、独立した行・ノードにしない。
- 伏線は語りの装置なので Audience 側に置く。Stage から見ると、伏線は「過去の出来事」と写像のエッジで分かる。
- 項目の「見かけ」は Audience、「真」は Stage に書き、その差を写像（§3）に書く。同じ事実を二重に書かない。

## 2. 型（コアの Rust 型の素案）

すべての実体は不変の ID を持つ（短い乱数の文字列。ファイル内の参照は ID）。順序は ID と別の「順序キー」で持つ（§3）。

### 2.1 Audience 側

| 型 | 主な項目 | 備考 |
|---|---|---|
| AudienceItem | `id, akey（順序キー）, row: scenes\|understanding\|foreshadowing, kind, title, body, pov: 人物 ID（任意。scenes のみ）, division: 区切りの ID（任意）` | A 番号は `akey` から導く |
| ↳ kind（scenes） | `scene`（見せられる場面）、`narration`（語り手の言葉。旧ナレーション行） | |
| ↳ kind（understanding） | `misunderstanding`（誤解）、`question`（疑問）、`disclosure`（開示）、`surprise`（サプライズ）、`dramatic_irony`（劇的アイロニー）、`reaction`（観客の反応・推測。stage に写像が無くてよい） | 旧「情報ノード」のうち、観客の側の状態を移した |
| ↳ kind（foreshadowing） | `setup`（張る）、`payoff`（回収） | 伏線の糸は `Foreshadow`（下） |
| Foreshadow（伏線の糸） | `id, label, setups[AudienceItem], payoffs[AudienceItem]（0＝未回収）, concealed: bool（観客に伏せた伏線）, note` | 両端とも audience の項目。物語内の時間の向きは、写像先の stage の順（S 番号）から導出する（P10） |
| Division（区切り） | `id, level: volume\|episode\|chapter\|scene, label, start: AudienceItem` | 話数・章。audience 側の区切り |
| StructureBand（構造の帯） | `id, scheme: ki-sho-ten-ketsu\|three-act\|…, label, from: AudienceItem, to: AudienceItem` | 起承転結。audience 側の区切り |
| ObservedRelation（観客から見える関係） | `id, at: AudienceItem, from, to, type, label, truth: RelationChange の ID（任意）` | 「観客から見える関係図」の元。真の関係と食い違うときは `truth` を写像で結ぶ |

### 2.2 Stage 側

| 型 | 主な項目 | 備考 |
|---|---|---|
| StageItem | `id, skey（順序キー）, lane: 人物 ID\|World, world: World ID, kind: event\|interaction\|knowledge\|relation_change\|…, title, body, from, to（interaction のとき）, relation_type, story_time（任意の補助情報。順序は skey が正）` | S 番号は `skey` から導く。World の行は世界全体の出来事（魔法のルールの成立、世界の改変 等） |
| World（世界線） | `id, name, kind: main\|loop\|rewritten\|dream\|…, parent: World ID（継承元。任意）, branch_at: StageItem（分岐点）` | 周回・書き換え後の世界など。継承関係つき。**選んだ世界線とその継承元（分岐点まで）の項目だけ**を「その世界線の事実」とする（P2・P3・P7） |
| Character（人物）・Entity（実体） | 人物は `id, name, aliases[], color, group, notes`。人物 × 世界線の実体 `Entity { character, world, appears: StageItem, exits[{item, state}] }` | 登場・退場（ライフライン）は実体ごと（P2）。状態の語彙（死亡・消滅・概念化 等）は作品ごとに定義（P8）。変身は実体をつなぐ `Transformation { from_entity, to_entity, at }`（P6）。群れは個体を持つ集団の実体（P11）。**これらは Stage のモデルの問題として残り、S1 の型の確定で取り込む** |
| Knowledge（人物の知識） | `id, holder: 人物 ID, fact: Fact ID, state: knows\|suspects\|unaware\|misbelieves\|withheld, at: StageItem, resolves: 前の Knowledge の ID` | holder は人物のみ（観客は holder にしない）。Q23 で「人物も観察者」へ一般化できる |
| Fact（事実） | `id, statement, true_in_story: bool` | 物語世界の事実・秘密 |
| RelationChange（真の関係の変化） | `id, world, at: StageItem, from, to, type（「なし」で終了）, label, cause: StageItem（任意）` | 有向。時点 t の関係は「t 以前の最後の変化」で導出（世界線の継承をたどる） |
| RelationType | `id, name, color, stroke, weight` | 作品ごとの語彙 |
| MapNode（マップの要素） | `id, column: theme\|symbol\|rule, label, body, truth: true\|false\|unknown, disclosed_at: AudienceItem（任意。rule のみ）` | 法則の**事実**は Stage、**開示時点は Audience 側の情報**として `disclosed_at` に持つ（P12） |
| MapEdge | `id, from, to, interpretive: bool, label` | 端点はマップの要素か StageItem・AudienceItem |

### 2.3 写像（Mapping）

| 項目 | 内容 |
|---|---|
| 型 | `Mapping { id, audience: AudienceItem の ID, stage: StageItem の ID（または Knowledge・RelationChange）, kind, note }`。1本のエッジは 1対1。多対多は複数本で表す |
| kind（確定） | `same`（一致。細くラベルなし）／`appearance`（見かけが違う）／`misread`（曲解へ誘導）／`hidden`（一部を隠す）／`reveal`（後から開示）／`irony`（観客は知り人物は知らない、またはその逆） |
| note | 相違の説明文。`same` 以外は必須（空なら整合チェックが指摘） |
| 順序の反転 | 保存せず導出する。§4 の反転検出で、反転に関わるエッジに印を付ける |
| 未写像（確定） | Stage の項目に写像が無い＝「描かれない出来事」。Audience だけの項目＝「観客の反応・推測」。どちらも許す。意図的かの区別は `unmapped_ok: bool`（項目の属性）で持つ（N2、§6） |
| 情報の非対称 | 「Understanding の項目」と「Knowledge」を結ぶ `irony` の写像で表す（旧「情報の非対称のエッジ」を置き換え。Q21 は写像の候補の自動提示として引き継ぐ） |

## 3. 順番: 不変の ID と順序キー（提案。Q22）

- 画面の **A 番号**（A1, A2, …）と **S 番号**（S1, S2, …）は、層ごとに独立。
- 提案: 内部は「不変の ID」と「順序キー（分数・疎なキー。例: 文字列の順位キー）」に分け、画面の番号は、順序キーで並べた**通し番号**（1 始まり）として導く。
  - 利点: 途中への挿入・並べ替えで他の項目の保存内容を書き換えない（git の差分が小さい）。参照は ID なので壊れない。
  - 注意: 画面の番号は挿入で変わる。メモや会話で「A12」と書いたものはずれる。必要なら、項目に「固定の呼び名」（ラベル）を任意で付けられるようにする。
- 代案: 番号そのものを保存する（読みやすいが、挿入のたびに後ろ全部が書き換わる）。
- 順序キーの再均衡（キーが長くなりすぎたとき）は、取り消せる1コマンドとして行う。

## 4. 並べ替え（Order by: Audience / Stage）の配置規則（確定。純関数としてコアに置く）

入力: Audience 項目の列（A 順）、Stage 項目の列（S 順）、写像の集合、主の層 `primary ∈ {Audience, Stage}`。出力: 各項目の列番号（整数。同じ列に主と従が並ぶ）と、列ごとの帯の値。

1. 主の項目を番号順に、列 1, 2, 3, … へ置く。
2. 従の項目で、写像先に主の項目を持つものは、**写像先の主の項目のうち最も早い列**に揃えて置く。二つ目以降の写像先へのエッジは斜めに引く。
3. 同じ列に従の項目が複数あるときは、従の番号順に、最初の1つをその列に置き、残りは**直後に列を足して**置く（足した列は主の項目を持たない）。
4. 写像の無い従の項目は、**自分の番号の直前の従の項目の列の後ろ**に新しい列を足して入れる。直前の従の項目が無い（先頭）ときは、列 1 の前に入れる。連続する写像の無い項目は、その順に並べる。
5. 従の側では、列の順に見ると番号が飛ぶ。その飛びが順番の差を表す（主 A・従 S なら、S の番号が列の順に前後する）。
6. 話数・章・起承転結の帯は Audience の項目、世界線の帯は Stage の項目から、**列ごとに**決める。主でない側の帯は、項目の無い列があるため飛び飛びになる（帯は、その側の項目を持つ列のうち隣り合うものを結んで描くか、飛びを見せるかを S2 で試作で決める）。
7. 決定性: 同じ入力から必ず同じ配置になる（同順位は ID の順）。単体テスト: 写像なし／一致のみ／反転あり／1対多・多対1／未写像の先頭・末尾・連続／主の切り替えで主の項目の列が変わらない、を網羅。

### 反転の検出

写像 (a₁, s₁)、(a₂, s₂) で、a₁ < a₂ かつ s₁ > s₂ となる組を「反転」とし、関わるエッジに印を付ける（O(m log m) の反転数え上げ）。同じ項目を共有するエッジ同士は比べない。反転は「回想」「時系列の入れ替え」の自動検出になる（P1）。

## 5. 時点カーソル（計算の規則は未決）

- カーソルは列を選ぶ。その列までの **観客の時点（A 番号）** と **物語の時点（S 番号）** を求める。
  - 案 1（試作 v0.4 の実装）: 「その列、または左で最も近い列にある項目の番号」。主の側では案 2 と同じ値になり、従の側では列に見えている項目の時点を指すので、Stage の順に並べて回想の列を選ぶと Audience の時点はその回想の場面（例: A24）になる。
  - 案 2: 「その列までに現れた項目の最大番号」。観客の時点＝列 1〜c にある Audience 項目の最大 A 番号、物語の時点＝同じく Stage 項目の最大 S 番号。従の側では、まだ左にない先の場面まで「既に観た」扱いになる。
  - どちらにするかは未決（S5 で、試作の両方の挙動を比べて決める）。
  - 状態の計算は、番号が時点以下の全項目（その列までに画面に出ていなくてもよい）で行う。例: 回想を含む列で A の時点が進んでも、S の時点は「それまでに最も進んだ物語内の出来事」になる。
- 関係図は **Stage**（真の関係。選んだ世界線とその継承元だけ。S の時点で計算）と **Audience**（観客から見える関係。ObservedRelation を A の時点で計算）を切り替える。
- マップの法則は、観客の時点で `disclosed_at` が未開示なら区別して表示する（点線枠）。

## 6. 整合チェック（追加分）

| 検査 | 内容 |
|---|---|
| 未写像の stage の項目（N2） | 観客に一度も写像されない。`unmapped_ok`（描かれない出来事）なら除外 |
| audience だけの項目（N2） | Understanding の `reaction` 以外で、写像の無い項目 |
| 相違の説明なし | `same` 以外の写像で note が空 |
| 反転の確認 | 反転しているが `appearance`/`reveal` 等の種類が付いていない（回想なら意図的かの確認） |
| 開示が隠すより前 | `reveal` の audience 項目の A 番号が、対応する `hidden` より小さい |
| 回収が張るより前 | 伏線の payoff の A 番号が setup より小さい（旧: 語りの順での検査） |
| 世界線・実体 | 退場した実体が、同じ世界線（継承元を含む）で後の S 番号に現れる（P2） |

## 7. 保存形式への影響（案）

`audience.json`（AudienceItem・Foreshadow・Division・StructureBand・ObservedRelation）、`stage.json`（StageItem・World・Entity・Knowledge・Fact・RelationChange）、`mapping.json`（Mapping）、`map.json`、`characters.json`、`relations.json`（種類）、`view.json`（表示の状態。並べ替えの主の層、カーソル）。写像を別ファイルにすることで、層ごとの編集が git で衝突しにくい。

## 8. 例（まどか☆マギカ。要約のみ）

- 第1〜9話でほむらがまどかに敵対的に見える場面（A: Scenes）— 真は「まどかを守るための行動」（S: 周回の出来事）。写像 kind は `appearance`、note は「観客には敵対に見えるが、実際は守護」。
- 第10話の回想（A の後ろの方）— S では本編より前の周回の出来事。A の順と S の順が反転し、印が付く。Order by: Stage にすると回想が S の順の位置（本編の前）に移り、A の番号が飛ぶ。
