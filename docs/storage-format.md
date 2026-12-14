# 保存形式（PLAN §4.3）

（PLAN.md から移した本文。v0.3.2。S1 で確定）

### 4.3 保存形式（案。S1 で確定）

- 1作品＝1フォルダ（例: `<作品名>.terastory/`）。中身はテキストの JSON（UTF-8、2 字下げ、キーの順を固定、配列は順序キー→ID の順、末尾に改行）。git で差分を見られ、統合の衝突を小さくする。

  ```text
  <作品名>.terastory/
  ├── story.json        作品の情報、schema_version、レーンの並び
  ├── characters.json   人物・実体
  ├── audience.json     audience の項目（Scenes・Understanding・Foreshadowing）、伏線の糸、話数・章、起承転結、観客から見える関係
  ├── stage.json        stage の項目、世界線、人物の知識、事実、真の関係の変化
  ├── mapping.json      写像（audience と stage を結ぶエッジ）
  ├── relations.json    関係の種類（語彙）
  ├── map.json          テーマ・シンボル・法則とマップのエッジ
  └── view.json         表示の状態（スクロール位置、拡大率、関係図の人物の配置、ペインの大きさ）。内容と分ける
  ```

- 候補の比較: JSON（Rust の serde_json で確実、注釈が書けない）／YAML（人が読み書きしやすいが解釈の揺れがある）／TOML（入れ子が深いと読みにくい）／SQLite（速いが git で差分を見られない。正本にしない）。AI の推奨は JSON（§9.1 Q6）。
- 読み込みは外部の入力として扱う（他人の作品フォルダを開くことがある）: 大きさの上限、schema_version の確認、参照切れの検出、未知の項目は捨てずに残すかを S1 で決める。
- 版の互換: `schema_version` を持ち、古い版の読み込みは変換してから使う。1.0.0 より前は互換を保証しない（versioning.md）。
