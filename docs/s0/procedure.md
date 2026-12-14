# S0 の計測の手順（再現できる形）

計測の台本は [scripts/s0/measure.py](../../scripts/s0/measure.py)。生のログは [raw/](raw/)（パスは `~` に縮めた）。
結果のまとめは [../measurements.md](../measurements.md)。

## 生成データ

`terastory gen-sample <フォルダ>`（`crates/terastory-core/src/sample.rs`。種は固定で、同じデータを再現できる）。
1作品＝1フォルダの JSON（Q26 の仮決め）で、スクラッチ（`$TMPDIR/terastory-s0/sample.terastory`）に置き、リポジトリに入れない。

| 項目 | 数 |
|---|---|
| 人物（列） | 50（＋固定の列 5: Acts/Chapters/Scenes・Shots・Understanding・Mapping・World） |
| 行（配置後。Order by: Audience） | 1,991 |
| Shot／Understanding | 1,340／500 |
| Stage の項目（World 250・人物の出来事 1,500・相互作用 450） | 2,200（相互作用は両端の2ノード） |
| 写像のエッジ | 3,000（Shot へのグレー 約 2,200・Understanding へのブルー 約 800） |
| FS／PO の対 | 100（90 対が回収済み） |
| 区切り（Act 5・Chapter 25・Scene 250） | 280 の帯 |
| ノードの合計 | 5,676（Mapping 列のテキストを含む） |
| 作品フォルダの大きさ | 1.5 MB（JSON 5 ファイル） |

文字列は日本語が中心で、ASCII・記号・サロゲートペア（𠮷）・絵文字を混ぜた（フォントのフォールバック・文字幅の確認）。

## 1 回の計測（候補ごと・描き方ごとに 3 回。中央値）

1. 計測の前に、画面ロック（`ioreg -n Root -d1 -a` の `CGSSessionScreenIsLocked`）・最後の操作からの秒数（`ioreg -c IOHIDSystem` の `HIDIdleTime`）・負荷（`uptime`）・`build-queue status` を記録する（結果の `state_before`）。**他のビルド中には測らない**（候補ごとに直列）。
2. 実行ファイルをスクラッチの `.app` に包み（`Info.plist` と ad-hoc 署名）、起動の直前の時刻を `TERASTORY_MEASURE` で渡して `open -n -g -F` で起動する（LaunchServices 経由。前面に出さない。WebKit の子プロセスが responsibility でアプリに結び付く）。
   - 窓はキーの入力先にしない（Tauri `focused(false)`、GPUI `focus: false`）。利用者が Mac を使っている前提で、他の窓に隠れて描画が止まらないよう手前に浮かせる（`TERASTORY_ON_TOP=1`: Tauri `always_on_top`、GPUI `WindowKind::PopUp`）。窓は 1400×900（論理）。
   - App Nap を `-NSAppSleepDisabled YES` で止める。
3. `first_paint` の行を待つ。**初回描画** = 起動の直前の時刻 → 最初の描画の後のフレーム（Tauri は `requestAnimationFrame` を2回待った時点、GPUI は最初のフレームの `on_next_frame`）。データの読み込み・配置・IPC・描画を含む。
4. 3 秒待って**メモリ**: `proc_pid_rusage` の phys_footprint（`footprint` コマンドと同じ値）。Tauri は本体＋WebKit の子プロセス（WebContent・GPU・Networking）の合計と内訳。
5. 10 秒間の **無操作時の CPU**: `ps -o time=` の増分（プロセスごとの差の合計）。
6. 起動から 15 秒後にアプリの中の自動の操作が始まる（`TERASTORY_AUTO=scroll,drag,popup`。合成の OS のイベントは使わない）:
   - **縦スクロール** 8 秒（1,500 px/秒で上下に往復）、**横スクロール** 3 秒（1,000 px/秒）
   - **行のドラッグ** 3 秒（Shots の行をつかみ、下へ 200 px/秒）→ 離して確定、**列のドラッグ** 3 秒（人物の列の見出しをつかみ、右へ 150 px/秒）→ 確定。続けて行・列の追加と削除を1回ずつ
   - **ポップアップ** 20 回: 見えている項目を開き（「開く」の時刻 → 表示したフレーム）、タイトル・詳細に日本語（`テスト見出し「𠮷野」🌸`、全角スペース・改行・結合絵文字を含む）を入れて確定し、往復した文字列が一致するかを数える
   - 各区間で **フレームの間隔**（rAF／GPUI の render の間隔）と **1 フレームの仕事**（Tauri: 位置の変更＋描く命令＋DOM／Canvas への反映の JS の時間。WebKit のレイアウト・描画は含まない。GPUI: render の開始 → canvas の paint の終わり。GPU の時間は含まない）を記録する
7. 自動の操作の間の CPU、終わった直後と 10 秒後のメモリ。
8. アプリは 15 秒後に自分で終わる（`TERASTORY_QUIT_AFTER_AUTO`。保険に `TERASTORY_QUIT_SECS=150`）。残っていれば SIGTERM。WebKit の子プロセスが消えたことを確かめる。

## 測り方の注意（確度）

- この Mac は M1・8 GB。利用者が使用中で、他の作業（エージェント等）の負荷がある中での値。時間の絶対値は空いた Mac より大きく出る（推測）。負荷は各回の `state_before.load` に残した。
- 窓は手前に浮いているが前面（キーの入力先）ではない。フレームの間隔は OS の間引きの影響を受けうる（knowledge-base の「描画計測のフレーム間隔とCPUの仕事」）。そのため間隔と仕事を分けて記録した。
- Tauri の「仕事」は JS の部分だけで、WebKit のスタイル・レイアウト・描画・合成の時間は含まない。描画の重さはフレームの間隔の方に出る。
- 画面がロック中だった回は無い（各回の `state_before.screen_locked` が false）。
