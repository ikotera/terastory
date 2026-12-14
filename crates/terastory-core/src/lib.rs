//! terastory のコア（GUI・OS 非依存。PLAN §4.6・§8.1）。
//!
//! S0 の時点では、候補のフロントエンドの計測に使う生成データ（[`sample`]）と、
//! それを縦のタイムラインに並べる配置の簡易版（[`layout`]）だけを持つ。
//! 正式な型（docs/data-model.md）・読み込みの検証・保存は S1・S3 で作る。

pub mod layout;
pub mod sample;

/// アプリの版（ワークスペースの `Cargo.toml` が正本）。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
