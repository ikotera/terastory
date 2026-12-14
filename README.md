# terastory

小説・グラフィックノベルの物語を、視覚的に整理しながら作るためのストーリーエディタです。人物の関係とその変化、線形でない時間軸に沿ったプロット、伏線の張りと回収、テーマ・シンボル・世界の法則、観客が観察すること（audience）と物語世界で起こること（stage）の相違（見かけ・曲解・隠す・順番の前後）、サプライズ、起承転結、語りの視点を、タイムラインを中心にした1つの画面で組み立てることを目指しています。audience と stage は別の層・別の順番（A 番号・S 番号）で持ち、写像のエッジで結んで、どちらの順でも並べ替えられます（[docs/data-model.md](docs/data-model.md)）。

## 状態

S0（技術の比較と土台の計測）を終えたところです（v0.4.0）。フロントエンドは Tauri 2（画面は素の JavaScript と仮想化した SVG）、コアは Rust です（[docs/tech-selection.md](docs/tech-selection.md)、計測は [docs/measurements.md](docs/measurements.md)）。アプリはまだ空の窓だけで、タイムラインの表示は S2 で作ります。GUI は英語、当面は macOS のみで、将来の Windows・Linux 版に備えた移植性のある設計にします（[PLAN.md](PLAN.md) §4.6）。AI エージェント向けの入口は AGENTS.md です。計画は [PLAN.md](PLAN.md)、要望は [WISHLIST.md](WISHLIST.md) にあります。

```bash
cargo test                    # コア・CLI・プラットフォーム層の単体テスト（GUI を含まない）
cargo run -p terastory-app    # 空の窓（ステータスバーの右端に版）
```

## 試作

ブラウザで開ける単一の HTML の試作があります（例題: デスノート第一部のあらすじの要約）。

- v0.2 の統合試作（タイムライン・関係図・テーマと法則のマップの連動）: [design/ui-candidates/deathnote-part1/10-integrated-editor.html](design/ui-candidates/deathnote-part1/10-integrated-editor.html)
- v0.1 の5つの UI 案: [design/ui-candidates/deathnote-part1/](design/ui-candidates/deathnote-part1/)（生成スクリプトは [design/ui-candidates/gen_deathnote.py](design/ui-candidates/gen_deathnote.py)）

## ライセンス

MIT License と Apache License 2.0 の二重ライセンスです（[LICENSE-MIT](LICENSE-MIT)・[LICENSE-APACHE](LICENSE-APACHE)）。例題に使っている作品名・人物名は、それぞれの権利者に帰属します。
