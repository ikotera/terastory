//! terastory の GUI（Tauri 2）。S0 の土台: 空の窓に版を常に表示し、文言は1か所の辞書（ui/strings/en.json）から読む。
//!
//! タイムライン（S2）は experiments/s0/tauri の試作（仮想化した SVG）を元に作る。
//! 環境変数: `TERASTORY_MEASURE=<起動の時刻 ms>`（最初の描画までの時間を標準エラーに出す）、
//! `TERASTORY_QUIT_SECS=<秒>`（確認用。この秒数で自分で終わる）、`TERASTORY_NO_FOCUS=1`（確認用。前面に出さない）。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod strings;

use serde::Serialize;
use tauri::{WebviewUrl, WebviewWindowBuilder};

#[derive(Serialize)]
struct AppInfo {
    version: &'static str,
    /// 修飾キー抽象（Primary）の表記（⌘ / Ctrl）
    primary: &'static str,
    measure_launch_ms: Option<f64>,
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        version: terastory_core::VERSION,
        primary: terastory_platform::primary_modifier_label(terastory_platform::current_os()),
        measure_launch_ms: std::env::var("TERASTORY_MEASURE").ok().and_then(|v| v.parse().ok()),
    }
}

/// 文言の辞書（画面の JS へ渡す）
#[tauri::command]
fn strings() -> std::collections::HashMap<String, String> {
    strings::all().clone()
}

#[tauri::command]
fn log(line: String) {
    eprintln!("TS_STAT {line}");
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info, strings, log])
        .setup(|app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title(strings::get("app.title"))
                .inner_size(1200.0, 800.0)
                .min_inner_size(640.0, 400.0)
                // 確認・計測用: 利用者の入力を奪わないよう前面に出さない（TERASTORY_NO_FOCUS=1）
                .focused(std::env::var_os("TERASTORY_NO_FOCUS").is_none())
                .build()?;
            if let Some(secs) = std::env::var("TERASTORY_QUIT_SECS").ok().and_then(|v| v.parse::<f64>().ok()) {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs_f64(secs));
                    handle.exit(0);
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| eprintln!("terastory: {e}"));
}
