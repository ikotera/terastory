# 版の履歴（古い版。PLAN §10 から移した行）

| 版 | 日付 | 内容 |
|---|---|---|
| 0.1 | 2026-12-14 | 試作 v0.1: デスノート第一部を例にした5つの UI 案（commit `c795352`。タグなし） |
| 0.2 | 2026-12-14 | 試作 v0.2: タイムライン中心の統合エディタ（commit `9dfd14c`。タグなし） |
| 0.3.0 | 2026-12-14 | 計画の立ち上げ: PLAN.md 作成、WISHLIST.md の要望 12 件の転記と派生 19 件、ステップの設計、README.md・LICENSE・.gitignore を作成。AGENTS.md・CLAUDE.md は書き込みが保護されていたため案を作り、利用者の了解を得て指揮役が配置した（案の文書は削除済み）（タグ `v0.3.0`） |
| 0.3.1 | 2026-12-14 | 計画の改訂: GUI は英語（Q8）、当面 macOS のみで移植性を意識（Q9、§4.6）を決定済みにし、Q3〜Q7 を了承・異論なしに更新。要望 R-032〜R-034 を転記。SwiftUI を S0 の候補から外す。AGENTS.md・CLAUDE.md の配置を反映。§1.4 を docs/prior-knowledge.md へ移した（タグ `v0.3.1`） |
| 0.3.2 | 2026-12-14 | 計画の改訂（audience/stage の分離と写像）: 要望 R-035〜R-038 を転記。データモデルを audience（Scenes・Understanding・Foreshadowing）と stage（World・人物・世界線）の二層＋写像（same/appearance/misread/hidden/reveal/irony）＋独立した順番（A 番号・S 番号）＋並べ替え（Order by）に改め、詳細を docs/data-model.md へ。S1・S2・S5・S6・S7・S8・S9 の内容と完了条件を改訂（版番号の割当は不変）。Q22・Q23 を追加。問題点 P1〜P13 の分離後の状態を docs/complex-timeline-problems.md に追記（タグ `v0.3.2`） |
| 0.3.3 | 2026-12-15 | 計画の改訂（縦の時間軸・列構成・編集・AI 連携）: 要望 R-039〜R-051 を転記。時間軸を縦に、列を Acts/Chapters/Scenes・Shots・Understanding・Mapping・World・Characters に、伏線を FS／PO の番号対に、配色を簡素化。ポップアップ編集・行と列のドラッグ・構造化テキストの往復一致・あらすじ生成・AI 連携を追加。Q11・Q22・Q23 を決定、Q24〜Q27 を追加。S0 の対象と完了条件を改訂、S11〜S13 を（あらすじ・AI 連携・アプリ化に）再編。N2 の例を訂正（タグ `v0.3.3`） |
