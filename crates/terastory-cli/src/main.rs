//! terastory の CLI。
//!
//! - `terastory gen-sample <出力フォルダ>`: S0 の計測用の生成データ（人物 50・約 2,000 行・写像 3,000）を
//!   1作品＝1フォルダの JSON で書く。出力はスクラッチ（`$TMPDIR`）に置く（リポジトリに入れない）
//! - `terastory layout <作品フォルダ>`: 配置の結果の要約（行数・ノード数・エッジ数・反転の数）
//! - `terastory --version`

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use terastory_core::{layout, sample};

fn usage() -> ExitCode {
    eprintln!("Usage: terastory gen-sample <dir> | layout <dir> | --version");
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
            let Some(dir) = args.get(1).map(PathBuf::from) else { return usage() };
            let t = Instant::now();
            let work = sample::generate(&sample::Params::default());
            if let Err(e) = sample::write_folder(&work, &dir) {
                eprintln!("terastory: {e}");
                return ExitCode::FAILURE;
            }
            println!("wrote {} in {:.1} ms", dir.display(), t.elapsed().as_secs_f64() * 1000.0);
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
