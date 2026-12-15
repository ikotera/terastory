//! S0 の候補: Tauri 2 の最小のタイムライン（docs/steps/S0.md の 1〜4）。
//!
//! 画面は ui/（素の JavaScript）。描き方は `TERASTORY_RENDER`（`svg`＝仮想化した SVG・`svgfull`＝全部を1枚の SVG・
//! `canvas`＝Canvas 2D・`empty`＝空の窓）。データはコア（terastory-core）が読み込み・配置した結果を
//! 1回の IPC で渡す。計測の仕組み（環境変数）は ui/timeline.js の先頭と docs/s0/procedure.md。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod snapshot;

use std::sync::Mutex;
use std::time::Instant;

use serde::Serialize;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

struct State {
    view_json: Mutex<Option<Vec<u8>>>,
    /// ポップアップで編集した項目（id → (title, body)）。S0 では保存せず、文字列の往復だけを確かめる
    edits: Mutex<std::collections::HashMap<String, (String, String)>>,
    started: Instant,
}

#[derive(Serialize)]
struct Config {
    version: &'static str,
    render: String,
    measure_launch_ms: Option<f64>,
    auto: String,
    auto_delay_ms: u64,
    snapshot: Option<String>,
    quit_after_auto: bool,
    since_main_ms: f64,
}

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty())
}

/// `.app`（Contents/MacOS/ の中の実行ファイル）として起動されたときの Contents/Resources。
fn bundle_resources() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let macos = exe.parent()?;
    if macos.file_name()? != "MacOS" {
        return None;
    }
    let contents = macos.parent()?;
    (contents.file_name()? == "Contents").then(|| contents.join("Resources"))
}

/// 例題データの場所。`stress` なら Stress の分布（`TERASTORY_S0_DATA_STRESS`、無ければ同梱の
/// sample-stress.terastory）、それ以外は Realistic（`TERASTORY_S0_DATA`、無ければ同梱の sample.terastory）。
fn data_dir(stress: bool) -> Option<String> {
    let (var, name) = if stress {
        ("TERASTORY_S0_DATA_STRESS", "sample-stress.terastory")
    } else {
        ("TERASTORY_S0_DATA", "sample.terastory")
    };
    env(var).or_else(|| {
        let p = bundle_resources()?.join(name);
        p.is_dir().then(|| p.to_string_lossy().into_owned())
    })
}

#[tauri::command]
fn config(state: tauri::State<'_, State>) -> Config {
    Config {
        version: terastory_core::VERSION,
        render: env("TERASTORY_RENDER").unwrap_or_else(|| "svg".into()),
        measure_launch_ms: env("TERASTORY_MEASURE").and_then(|v| v.parse().ok()),
        auto: env("TERASTORY_AUTO").unwrap_or_default(),
        auto_delay_ms: env("TERASTORY_AUTO_DELAY_MS").and_then(|v| v.parse().ok()).unwrap_or(0),
        snapshot: env("TERASTORY_SNAPSHOT"),
        quit_after_auto: env("TERASTORY_QUIT_AFTER_AUTO").is_some(),
        since_main_ms: state.started.elapsed().as_secs_f64() * 1000.0,
    }
}

/// 作品フォルダを読み、配置した結果を JSON のバイト列で返す（JS 側で JSON.parse）。
/// `sample` は `realistic`（既定）か `stress`（窓の Sample の選択欄）。
#[tauri::command]
fn load_view(sample: Option<String>, state: tauri::State<'_, State>) -> Result<tauri::ipc::Response, String> {
    let t = Instant::now();
    let stress = sample.as_deref() == Some("stress");
    let dir = data_dir(stress).ok_or(if stress {
        "no data: set TERASTORY_S0_DATA_STRESS (or use the bundled .app)"
    } else {
        "no data: set TERASTORY_S0_DATA (or use the bundled .app)"
    })?;
    let work = terastory_core::sample::read_folder(std::path::Path::new(&dir))?;
    let read_ms = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let vm = terastory_core::layout::layout_by_audience(&work);
    let layout_ms = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let json = serde_json::to_vec(&vm).map_err(|e| e.to_string())?;
    eprintln!(
        "TS_STAT core read_ms={read_ms:.1} layout_ms={layout_ms:.1} serialize_ms={:.1} bytes={}",
        t.elapsed().as_secs_f64() * 1000.0,
        json.len()
    );
    if let Ok(mut g) = state.view_json.lock() {
        *g = Some(json.clone());
    }
    Ok(tauri::ipc::Response::new(json))
}

#[derive(Serialize)]
struct Edited {
    id: String,
    title: String,
    body: String,
}

/// ポップアップの確定。コア側に文字列を渡して戻す（日本語の往復の確認）。
#[tauri::command]
fn update_item(id: String, title: String, body: String, state: tauri::State<'_, State>) -> Edited {
    if let Ok(mut g) = state.edits.lock() {
        g.insert(id.clone(), (title.clone(), body.clone()));
    }
    Edited { id, title, body }
}

#[tauri::command]
fn log(line: String) {
    eprintln!("TS_STAT {line}");
}

#[tauri::command]
fn take_snapshot(window: tauri::WebviewWindow, path: String) -> Result<(), String> {
    snapshot::take(&window, path.into(), |r| match r {
        Ok(()) => eprintln!("TS_STAT snapshot ok"),
        Err(e) => eprintln!("TS_STAT snapshot error={e}"),
    })
}

#[tauri::command]
fn quit(app: tauri::AppHandle) {
    app.exit(0);
}

fn main() {
    let started = Instant::now();
    tauri::Builder::default()
        .manage(State {
            view_json: Mutex::new(None),
            edits: Mutex::new(Default::default()),
            started,
        })
        .invoke_handler(tauri::generate_handler![
            config,
            load_view,
            update_item,
            log,
            take_snapshot,
            quit
        ])
        .setup(move |app| {
            let render = env("TERASTORY_RENDER").unwrap_or_else(|| "svg".into());
            let w: f64 = env("TERASTORY_WIN_W").and_then(|v| v.parse().ok()).unwrap_or(1400.0);
            let h: f64 = env("TERASTORY_WIN_H").and_then(|v| v.parse().ok()).unwrap_or(900.0);
            let mut b = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title(format!("terastory S0 (Tauri, {render}) v{}", terastory_core::VERSION))
                .inner_size(w, h)
                .position(40.0, 60.0)
                // 利用者の入力を奪わない（キーの入力先にしない）。計測中に他の窓で隠れて描画が止まらないよう、
                // 計測では手前に浮かせる（TERASTORY_ON_TOP=1）。利用者が自分で開く .app では普通に前面に出す
                .focused(bundle_resources().is_some());
            if env("TERASTORY_ON_TOP").is_some() {
                b = b.always_on_top(true);
            }
            b.build()?;
            if let Some(secs) = env("TERASTORY_QUIT_SECS").and_then(|v| v.parse::<f64>().ok()) {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs_f64(secs));
                    eprintln!("TS_STAT quit_by_timer secs={secs}");
                    handle.exit(0);
                });
            }
            let _ = app.get_webview_window("main");
            Ok(())
        })
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| eprintln!("terastory-s0-tauri: {e}"));
}
