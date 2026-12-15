# 版の履歴（古い版。PLAN §10 から移した行）

| 版 | 日付 | 内容 |
|---|---|---|
| 0.1 | 2026-12-14 | 試作 v0.1: デスノート第一部を例にした5つの UI 案（commit `c795352`。タグなし） |
| 0.2 | 2026-12-14 | 試作 v0.2: タイムライン中心の統合エディタ（commit `9dfd14c`。タグなし） |
| 0.3.0 | 2026-12-14 | 計画の立ち上げ: PLAN.md 作成、WISHLIST.md の要望 12 件の転記と派生 19 件、ステップの設計、README.md・LICENSE・.gitignore を作成。AGENTS.md・CLAUDE.md は書き込みが保護されていたため案を作り、利用者の了解を得て指揮役が配置した（案の文書は削除済み）（タグ `v0.3.0`） |
| 0.3.1 | 2026-12-14 | 計画の改訂: GUI は英語（Q8）、当面 macOS のみで移植性を意識（Q9、§4.6）を決定済みにし、Q3〜Q7 を了承・異論なしに更新。要望 R-032〜R-034 を転記。SwiftUI を S0 の候補から外す。AGENTS.md・CLAUDE.md の配置を反映。§1.4 を docs/prior-knowledge.md へ移した（タグ `v0.3.1`） |
| 0.3.2 | 2026-12-14 | 計画の改訂（audience/stage の分離と写像）: 要望 R-035〜R-038 を転記。データモデルを audience（Scenes・Understanding・Foreshadowing）と stage（World・人物・世界線）の二層＋写像（same/appearance/misread/hidden/reveal/irony）＋独立した順番（A 番号・S 番号）＋並べ替え（Order by）に改め、詳細を docs/data-model.md へ。S1・S2・S5・S6・S7・S8・S9 の内容と完了条件を改訂（版番号の割当は不変）。Q22・Q23 を追加。問題点 P1〜P13 の分離後の状態を docs/complex-timeline-problems.md に追記（タグ `v0.3.2`） |
| 0.3.3 | 2026-12-15 | 計画の改訂（縦の時間軸・列構成・編集・AI 連携）: 要望 R-039〜R-051 を転記。時間軸を縦に、列を Acts/Chapters/Scenes・Shots・Understanding・Mapping・World・Characters に、伏線を FS／PO の番号対に、配色を簡素化。ポップアップ編集・行と列のドラッグ・構造化テキストの往復一致・あらすじ生成・AI 連携を追加。Q11・Q22・Q23 を決定、Q24〜Q27 を追加。S0 の対象と完了条件を改訂、S11〜S13 を（あらすじ・AI 連携・アプリ化に）再編。N2 の例を訂正（タグ `v0.3.3`） |
| 0.4.0 | 2026-12-15 | S0: 技術の比較と土台の計測。Tauri 2（SVG 仮想化・SVG 全描画・Canvas）と GPUI で最小のタイムラインを試作・計測し、Tauri 2＋仮想化した SVG に確定（§1.3）。Cargo ワークスペース（core・platform・cli・app）、空の窓に版を常時表示、文言の辞書の入口、版の更新のスクリプト（版の正本を Cargo.toml へ）、Actions（コアの試験を macOS・Linux・Windows で）を置いた（タグ `v0.4.0`） |
| 0.4.1 | 2026-12-15 | 修正: プラットフォーム層の設定の場所の試験が Windows の CI で落ちた（XDG_CONFIG_HOME の絶対パスの判定を実行中の OS の規則で行っていた）。`/` で始まるかで判定するように直した（タグ `v0.4.1`） |
| 0.4.2 | 2026-12-15 | テスト用ビルドを Actions に移す。`test-build.yml`（手動）で Tauri 試作の .app（例題データ同梱・アドホック署名）を組み立て、プレリリース `s0-test` に添付して直接 URL で配る。.app は環境変数なしで同梱データを開き、窓が前面に出て、窓の中で描き方（SVG・Canvas・SVG 全描画）を切り替えられる。docs/s0/user-check.md を手元でビルドしない手順に書き直した（タグ `v0.4.2`） |

# PLAN の変更履歴（PLAN §13 から移した行）

| 日付 | 内容 |
|---|---|
| 2026-12-14 | 初版作成（v0.3.0 と同じ commit）。WISHLIST.md の見出し（`# WISHLIST`）をテンプレートの書式に合わせて外した（要望の文言は変えていない）。AGENTS.md・CLAUDE.md の案を作った（のち利用者の了解を得て配置済み）。
| 2026-12-14 | v0.3.1: 利用者の回答を反映（§9.1・§4.6・§7.3・§8）。§1.4 を docs/prior-knowledge.md へ移した |
| 2026-12-15 | v0.4.0: §1.3・§8.1 を確定、§11 に S0 の計測、§4.2 の列の構成の表を docs/data-model.md に任せて要約にした、§8.3 を docs/step-order.md へ移した（60 KB の目安） |
| 2026-12-15 | v0.3.3: §7.3 に R-039〜R-051 を追加、R-013〜R-030 を docs/requirements-derived.md へ、§9.1 の表を docs/decisions.md へ移した（60 KB の目安）。§4.2・§8・§9 を改訂 |
| 2026-12-14 | v0.3.2: audience/stage の分離・写像・独立した順番・並べ替えへ改訂（§4.2・§4.5・§7.3・§8・§9.2。詳細は docs/data-model.md）。旧要望 R-008・R-010 などは削除せず備考で改訂を明記 |
