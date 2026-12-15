//! terastory の CLI。
//!
//! - `terastory gen-sample [--stress] <出力フォルダ>`: S0 の計測用の生成データ（人物 50・約 2,000 行・写像 3,000）を
//!   1作品＝1フォルダの JSON で書く。写像の分布は既定が現実的な分布（Realistic）、`--stress` で従来の一様に近い
//!   ランダム。出力はスクラッチ（`$TMPDIR`）に置く（リポジトリに入れない）
//! - `terastory layout <作品フォルダ> [--json <出力>]`: 配置の結果の要約（行数・ノード数・エッジ数・反転の数）。
//!   `--json` で画面に渡す配置の結果（ViewModel）を書く（ブラウザーでの画面の確認用）
//! - `terastory --version`

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use terastory_core::{layout, sample};

fn usage() -> ExitCode {
    eprintln!("Usage: terastory gen-sample [--stress] <dir> | layout <dir> [--json <out>] | --version");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version" | "-V") => {
            println!("terastory {}", terastory_core::VERSION);
            ExitCode::SUCCESS
        }
        Some("gen-sample") => {
            let stress = args.iter().any(|a| a == "--stress");
            let Some(dir) = args.iter().skip(1).find(|a| !a.starts_with("--")).map(PathBuf::from) else {
                return usage();
            };
            let t = Instant::now();
            let mix = if stress { sample::Mix::Stress } else { sample::Mix::Realistic };
            let work = sample::generate(&sample::Params { mix, ..sample::Params::default() });
            if let Err(e) = sample::write_folder(&work, &dir) {
                eprintln!("terastory: {e}");
                return ExitCode::FAILURE;
            }
            println!("wrote {} ({mix:?}) in {:.1} ms", dir.display(), t.elapsed().as_secs_f64() * 1000.0);
            ExitCode::SUCCESS
        }
        Some("layout") => {
            let Some(dir) = args.get(1).map(PathBuf::from) else { return usage() };
            let t = Instant::now();
            let work = match sample::read_folder(&dir) {
                Ok(w) => w,
                Err(e) => {
                    eprintln!("terastory: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let read_ms = t.elapsed().as_secs_f64() * 1000.0;
            let t = Instant::now();
            let vm = layout::layout_by_audience(&work);
            let layout_ms = t.elapsed().as_secs_f64() * 1000.0;
            let t = Instant::now();
            let json = serde_json::to_string(&vm).unwrap_or_default();
            let ser_ms = t.elapsed().as_secs_f64() * 1000.0;
            if let Some(i) = args.iter().position(|a| a == "--json") {
                let Some(out) = args.get(i + 1) else { return usage() };
                if let Err(e) = std::fs::write(out, &json) {
                    eprintln!("terastory: {out}: {e}");
                    return ExitCode::FAILURE;
                }
            }
            println!(
                "columns={} rows={} nodes={} bands={} map_edges={} interactions={} inversions={} read_ms={read_ms:.1} layout_ms={layout_ms:.1} viewmodel_json_bytes={} serialize_ms={ser_ms:.1}",
                vm.columns.len(),
                vm.rows,
                vm.nodes.len(),
                vm.bands.len(),
                vm.map_edges.len(),
                vm.interactions.len(),
                vm.inversions,
                json.len()
            );
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}
