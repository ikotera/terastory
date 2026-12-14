//! S0 の候補: GPUI の最小のタイムライン（docs/steps/S0.md の 1〜4）。
//!
//! タイムラインは1つの `canvas` に自前で描く（四角・線・点線のパス・文字の整形）。見えている行と列だけを描く。
//! スクロールは自前（ホイールの量で位置を動かす。スクロールバーは S0 では無い）。
//! ポップアップは GPUI Kit の Input・Textarea（日本語入力は GPUI Kit の実装に任せる）。
//! 環境変数は Tauri の試作と同じ（docs/s0/procedure.md）: TERASTORY_S0_DATA・TERASTORY_RENDER（timeline|empty）・
//! TERASTORY_MEASURE（起動の時刻 ms）・TERASTORY_AUTO（scroll,drag,popup）・TERASTORY_AUTO_DELAY_MS・
//! TERASTORY_QUIT_AFTER_AUTO・TERASTORY_QUIT_SECS・TERASTORY_ON_TOP・TERASTORY_WIN_W／H。

// GPUI の derive が `gpui::` の名前で展開されるため（GPUI Kit の説明どおり）
extern crate gpui_kit as gpui;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::*;
use terastory_core::layout::{ColumnKind, NodeKind, ViewModel};

const ROWH: f32 = 30.0;
const HEADH: f32 = 34.0;
const CHARW: f32 = 120.0;
const FIXW: [f32; 5] = [200.0, 170.0, 170.0, 150.0, 130.0];
const LEFTW: f32 = 540.0;
const STRIP: [f32; 4] = [0.0, 40.0, 80.0, 200.0];
const FONT_SIZE: f32 = 12.0;

/// 画面の文言の辞書（GUI は英語。R-032）
fn tr(k: &str) -> &str {
    match k {
        "col.divisions" => "Acts / Chapters / Scenes",
        "col.shots" => "Shots",
        "col.understanding" => "Understanding",
        "col.mapping" => "Mapping",
        "col.world" => "World",
        "addRow" => "Add Row",
        "delRow" => "Delete Row",
        "addCol" => "Add Character",
        "delCol" => "Delete Character",
        "save" => "Save",
        "cancel" => "Cancel",
        "title" => "Title",
        "details" => "Details",
        "newShot" => "New shot",
        "newCharacter" => "New character",
        other => other,
    }
}

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty())
}
fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0)
}
fn stat(line: &str) {
    eprintln!("TS_STAT {line}");
}
fn hex(s: &str) -> Hsla {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0x8e8e93);
    rgb(v).into()
}
fn summarize(xs: &[f64]) -> String {
    if xs.is_empty() {
        return "frames=0".into();
    }
    let mut s = xs.to_vec();
    s.sort_by(f64::total_cmp);
    let n = xs.len();
    let avg = xs.iter().sum::<f64>() / n as f64;
    let p99 = s.get(((n as f64 * 0.99).ceil() as usize).saturating_sub(1).min(n - 1)).copied().unwrap_or(0.0);
    let over = xs.iter().filter(|&&v| v > 1000.0 / 60.0 + 0.5).count() as f64 * 100.0 / n as f64;
    let over25 = xs.iter().filter(|&&v| v > 25.0).count() as f64 * 100.0 / n as f64;
    format!(
        "frames={n} avg_ms={avg:.2} p99_ms={p99:.2} max_ms={:.2} over_16_7_pct={over:.1} over_25_pct={over25:.1}",
        s.last().copied().unwrap_or(0.0)
    )
}
fn tri(travel: f32, max: f32) -> f32 {
    if max <= 0.0 {
        return 0.0;
    }
    let p = max * 2.0;
    let v = travel % p;
    if v > max { p - v } else { v }
}

/// 写像のエッジ（点線）の描き方（TERASTORY_EDGES）。比較用
#[derive(Clone, Copy, PartialEq)]
enum EdgesMode {
    /// PathBuilder の dash_array（既定）
    Path,
    /// 小さな四角の並び
    Quads,
    /// 描かない（切り分け用）
    None,
}

#[derive(Clone, Copy)]
enum Target {
    Node(usize),
    Band(usize),
}

struct Popup {
    target: Target,
    title: Entity<InputState>,
    body: Entity<TextareaState>,
    x: f32,
    y: f32,
    _subs: Vec<Subscription>,
}

#[derive(Clone, Copy)]
enum Drag {
    Row { from: usize, to: usize, y: f32 },
    Col { from: usize, to: usize, x: f32 },
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Off,
    Wait(Instant),
    ScrollV(Instant),
    ScrollH(Instant),
    DragRow(Instant),
    DragCol(Instant),
    Popup(usize, bool),
    Done,
}

struct Pending {
    x0: f32,
    y0: f32,
    hit: Hit,
}

#[derive(Clone, Copy, Default)]
struct Hit {
    head: bool,
    col: Option<usize>,
    di: Option<usize>,
    dr: Option<usize>,
    node: Option<usize>,
    band: Option<usize>,
    x: f32,
    y: f32,
}

struct Timeline {
    vm: Option<ViewModel>,
    dead_node: HashSet<usize>,
    dead_col: HashSet<usize>,
    col_order: Vec<usize>,
    col_x: Vec<f32>,
    total_w: f32,
    row_at: Vec<usize>,
    row_pos: Vec<i64>,
    row_nodes: Vec<Vec<usize>>,
    row_inter: Vec<Vec<usize>>,
    cell: HashMap<(usize, u32), usize>,
    sx: f32,
    sy: f32,
    selected: Option<usize>,
    selected_col: Option<usize>,
    drag: Option<Drag>,
    pending: Option<Pending>,
    popup: Option<Popup>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    fit_cache: Rc<RefCell<HashMap<(SharedString, u32), SharedString>>>,
    // 計測
    measure_launch: Option<f64>,
    main_started: Instant,
    first_done: bool,
    phase: Phase,
    auto: String,
    quit_after_auto: bool,
    last_frame: Option<Instant>,
    intervals: Vec<f64>,
    work: Rc<RefCell<Vec<f64>>>,
    render_started: Rc<Cell<Option<Instant>>>,
    popup_t0: Rc<Cell<Option<Instant>>>,
    popup_ms: Rc<RefCell<Vec<f64>>>,
    popup_ok: usize,
    popup_cand: Vec<usize>,
    drag_check: (usize, usize, usize),
    status: SharedString,
    start_row: Option<usize>,
    edges_mode: EdgesMode,
    _tasks: Vec<Task<()>>,
}

impl Timeline {
    fn new(vm: Option<ViewModel>, main_started: Instant, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut t = Self {
            vm,
            dead_node: HashSet::new(),
            dead_col: HashSet::new(),
            col_order: vec![],
            col_x: vec![],
            total_w: 0.0,
            row_at: vec![],
            row_pos: vec![],
            row_nodes: vec![],
            row_inter: vec![],
            cell: HashMap::new(),
            sx: 0.0,
            sy: 0.0,
            selected: None,
            selected_col: None,
            drag: None,
            pending: None,
            popup: None,
            bounds: Rc::new(Cell::new(Bounds::default())),
            fit_cache: Rc::new(RefCell::new(HashMap::new())),
            measure_launch: env("TERASTORY_MEASURE").and_then(|v| v.parse().ok()),
            main_started,
            first_done: false,
            phase: Phase::Off,
            auto: env("TERASTORY_AUTO").unwrap_or_default(),
            quit_after_auto: env("TERASTORY_QUIT_AFTER_AUTO").is_some(),
            last_frame: None,
            intervals: vec![],
            work: Rc::new(RefCell::new(vec![])),
            render_started: Rc::new(Cell::new(None)),
            popup_t0: Rc::new(Cell::new(None)),
            popup_ms: Rc::new(RefCell::new(vec![])),
            popup_ok: 0,
            popup_cand: vec![],
            drag_check: (0, 0, 0),
            status: "Ready".into(),
            start_row: env("TERASTORY_START_ROW").and_then(|v| v.parse().ok()),
            edges_mode: match env("TERASTORY_EDGES").as_deref() {
                Some("quads") => EdgesMode::Quads,
                Some("none") => EdgesMode::None,
                _ => EdgesMode::Path,
            },
            _tasks: vec![],
        };
        t.index();
        if let Some(secs) = env("TERASTORY_QUIT_SECS").and_then(|v| v.parse::<f64>().ok()) {
            t._tasks.push(cx.spawn(async move |_, cx| {
                cx.background_executor().timer(Duration::from_secs_f64(secs)).await;
                stat(&format!("quit_by_timer secs={secs}"));
                cx.update(|cx| cx.quit());
            }));
        }
        let _ = window;
        t
    }

    fn index(&mut self) {
        let Some(vm) = &self.vm else { return };
        let rows = vm.rows as usize;
        self.row_nodes = vec![vec![]; rows];
        self.row_inter = vec![vec![]; rows];
        for (i, n) in vm.nodes.iter().enumerate() {
            if let Some(v) = self.row_nodes.get_mut(n.row as usize) {
                v.push(i);
            }
            self.cell.insert((n.row as usize, n.col), i);
        }
        for (i, e) in vm.interactions.iter().enumerate() {
            if let Some(n) = vm.nodes.get(e.a as usize)
                && let Some(v) = self.row_inter.get_mut(n.row as usize)
            {
                v.push(i);
            }
        }
        self.col_order = (0..vm.columns.len()).collect();
        self.row_at = (0..rows).collect();
        self.recalc_cols();
        self.recalc_rows();
    }
    fn col_w(c: usize) -> f32 {
        FIXW.get(c).copied().unwrap_or(CHARW)
    }
    fn recalc_cols(&mut self) {
        let n = self.vm.as_ref().map_or(0, |v| v.columns.len());
        self.col_x = vec![-1.0; n];
        let mut x = 0.0;
        for &c in &self.col_order {
            if let Some(v) = self.col_x.get_mut(c) {
                *v = x;
            }
            x += Self::col_w(c);
        }
        self.total_w = x;
    }
    fn recalc_rows(&mut self) {
        self.row_pos = vec![-1; self.row_nodes.len()];
        for (dr, &lr) in self.row_at.iter().enumerate() {
            if let Some(v) = self.row_pos.get_mut(lr) {
                *v = dr as i64;
            }
        }
    }
    fn alive(&self, i: usize) -> bool {
        let Some(n) = self.vm.as_ref().and_then(|v| v.nodes.get(i)) else { return false };
        !self.dead_node.contains(&i)
            && !self.dead_col.contains(&(n.col as usize))
            && self.row_pos.get(n.row as usize).copied().unwrap_or(-1) >= 0
    }
    fn screen_x(&self, c: usize) -> f32 {
        let x = self.col_x.get(c).copied().unwrap_or(0.0);
        if c < 3 { x } else { x - self.sx }
    }
    fn node_rect(&self, i: usize) -> (f32, f32, f32, f32) {
        let Some(n) = self.vm.as_ref().and_then(|v| v.nodes.get(i)) else { return (0.0, 0.0, 0.0, 0.0) };
        let dr = self.row_pos.get(n.row as usize).copied().unwrap_or(0) as f32;
        (
            self.screen_x(n.col as usize) + 3.0,
            HEADH + dr * ROWH - self.sy + 3.0,
            Self::col_w(n.col as usize) - 6.0,
            ROWH - 6.0,
        )
    }
    fn view_size(&self) -> (f32, f32) {
        let b = self.bounds.get();
        (f32::from(b.size.width), f32::from(b.size.height))
    }
    fn clamp_scroll(&mut self) {
        let (w, h) = self.view_size();
        let max_y = (HEADH + self.row_at.len() as f32 * ROWH - h).max(0.0);
        let max_x = (self.total_w - w).max(0.0);
        self.sy = self.sy.clamp(0.0, max_y);
        self.sx = self.sx.clamp(0.0, max_x);
    }
    fn top_row(&self) -> usize {
        (self.sy / ROWH).floor().max(0.0) as usize
    }

    fn hit(&self, wx: f32, wy: f32) -> Hit {
        let b = self.bounds.get();
        let x = wx - f32::from(b.origin.x);
        let y = wy - f32::from(b.origin.y);
        let mut h = Hit { x, y, ..Default::default() };
        for (k, &c) in self.col_order.iter().enumerate() {
            let cx = self.screen_x(c);
            if c >= 3 && cx + Self::col_w(c) <= LEFTW {
                continue;
            }
            if x >= cx && x < cx + Self::col_w(c) {
                h.col = Some(c);
                h.di = Some(k);
                break;
            }
        }
        if y < HEADH {
            h.head = true;
            return h;
        }
        let dr = ((y - HEADH + self.sy) / ROWH).floor();
        if dr < 0.0 || dr as usize >= self.row_at.len() {
            return h;
        }
        let dr = dr as usize;
        h.dr = Some(dr);
        let lr = self.row_at.get(dr).copied().unwrap_or(0);
        if let Some(c) = h.col {
            h.node = self.cell.get(&(lr, c as u32)).copied().filter(|&i| self.alive(i));
            if c == 0
                && let Some(vm) = &self.vm
            {
                let level = if x < STRIP[1] { 0 } else if x < STRIP[2] { 1 } else { 2 };
                h.band = vm.bands.iter().position(|bd| {
                    let a = self.row_pos.get(bd.row_start as usize).copied().unwrap_or(-1);
                    let z = self.row_pos.get(bd.row_end as usize).copied().unwrap_or(-1);
                    bd.level == level && a >= 0 && a.min(z) <= dr as i64 && a.max(z) >= dr as i64
                });
            }
        }
        h
    }

    // ---- ドラッグ ----
    fn drag_begin_row(&mut self, dr: usize, y: f32) {
        self.drag = Some(Drag::Row { from: dr, to: dr, y });
    }
    fn drag_begin_col(&mut self, di: usize, x: f32) {
        self.drag = Some(Drag::Col { from: di, to: di, x });
    }
    fn drag_move(&mut self, x: f32, y: f32) {
        match self.drag {
            Some(Drag::Row { from, .. }) => {
                let to = (((y - HEADH + self.sy) / ROWH).round().max(0.0) as usize).min(self.row_at.len());
                self.drag = Some(Drag::Row { from, to, y });
            }
            Some(Drag::Col { from, .. }) => {
                let mut to = self.col_order.len();
                for k in 5..self.col_order.len() {
                    let c = self.col_order.get(k).copied().unwrap_or(0);
                    if x < self.screen_x(c) + CHARW / 2.0 {
                        to = k;
                        break;
                    }
                }
                self.drag = Some(Drag::Col { from, to: to.max(5), x });
            }
            None => {}
        }
    }
    fn drag_end(&mut self, commit: bool) {
        let Some(d) = self.drag.take() else { return };
        if !commit {
            return;
        }
        match d {
            Drag::Row { from, to, .. } if to != from && to != from + 1 && from < self.row_at.len() => {
                let lr = self.row_at.remove(from);
                let at = if to > from { to - 1 } else { to };
                self.row_at.insert(at.min(self.row_at.len()), lr);
                self.recalc_rows();
            }
            Drag::Col { from, to, .. } if to != from && to != from + 1 && from < self.col_order.len() => {
                let c = self.col_order.remove(from);
                let at = if to > from { to - 1 } else { to };
                self.col_order.insert(at.min(self.col_order.len()), c);
                self.recalc_cols();
            }
            _ => {}
        }
    }

    // ---- 行・列の追加と削除 ----
    fn add_row(&mut self) -> usize {
        let at = self
            .selected
            .filter(|&i| self.alive(i))
            .and_then(|i| self.vm.as_ref().and_then(|v| v.nodes.get(i)).map(|n| n.row as usize))
            .and_then(|r| self.row_pos.get(r).copied())
            .map_or(self.top_row(), |p| p as usize + 1);
        let lr = self.row_nodes.len();
        let Some(vm) = self.vm.as_mut() else { return 0 };
        vm.nodes.push(terastory_core::layout::Node {
            id: format!("new-{lr}"),
            row: lr as u32,
            col: 1,
            kind: NodeKind::Shot,
            title: tr("newShot").into(),
            body: String::new(),
            badge: String::new(),
        });
        let ni = vm.nodes.len() - 1;
        self.row_nodes.push(vec![ni]);
        self.row_inter.push(vec![]);
        self.cell.insert((lr, 1), ni);
        self.row_at.insert(at.min(self.row_at.len()), lr);
        self.recalc_rows();
        self.selected = Some(ni);
        ni
    }
    fn delete_row(&mut self) -> bool {
        let Some(i) = self.selected.filter(|&i| self.alive(i)) else { return false };
        let Some(r) = self.vm.as_ref().and_then(|v| v.nodes.get(i)).map(|n| n.row as usize) else { return false };
        let Some(&dr) = self.row_pos.get(r) else { return false };
        if dr < 0 {
            return false;
        }
        self.row_at.remove(dr as usize);
        self.recalc_rows();
        self.selected = None;
        true
    }
    fn add_column(&mut self) -> usize {
        let Some(vm) = self.vm.as_mut() else { return 0 };
        let i = vm.columns.len();
        vm.columns.push(terastory_core::layout::Column {
            key: format!("new-c{i}"),
            title: tr("newCharacter").into(),
            kind: ColumnKind::Character,
            color: "#5e5ce6".into(),
        });
        self.col_order.push(i);
        self.recalc_cols();
        self.selected_col = Some(i);
        i
    }
    fn delete_column(&mut self) -> bool {
        let Some(c) = self.selected_col.filter(|&c| c >= 5) else { return false };
        self.col_order.retain(|&x| x != c);
        self.dead_col.insert(c);
        self.recalc_cols();
        self.selected_col = None;
        true
    }

    // ---- ポップアップ ----
    fn open_popup(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let (title, body) = match (target, &self.vm) {
            (Target::Node(i), Some(vm)) => vm.nodes.get(i).map(|n| (n.title.clone(), n.body.clone())).unwrap_or_default(),
            (Target::Band(i), Some(vm)) => vm.bands.get(i).map(|n| (n.title.clone(), n.body.clone())).unwrap_or_default(),
            _ => Default::default(),
        };
        let b = self.bounds.get();
        let (mut x, mut y) = (300.0, 120.0);
        if let Target::Node(i) = target {
            let r = self.node_rect(i);
            x = r.0;
            y = r.1 + r.3 + 4.0;
        }
        let (mut w, mut h) = (f32::from(b.size.width), f32::from(b.size.height));
        if w <= 0.0 {
            // 最初のフレームの前（大きさがまだ分からない）は窓の大きさで代える
            let vs = window.viewport_size();
            (w, h) = (f32::from(vs.width), f32::from(vs.height) - 36.0);
        }
        x = x.min(w - 360.0).max(8.0);
        if y + 240.0 > h {
            y = (y - 240.0 - ROWH).max(8.0);
        }
        let title_state = cx.new(|cx| InputState::new(window, cx).default_value(title));
        let body_state = cx.new(|cx| TextareaState::new(window, cx).default_value(body));
        let sub = cx.subscribe_in(&title_state, window, |this, _, ev: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { .. } = ev {
                this.save_popup(window, cx);
            }
        });
        title_state.update(cx, |s, cx| s.focus(window, cx));
        self.popup = Some(Popup {
            target,
            title: title_state,
            body: body_state,
            x,
            y: y + f32::from(b.origin.y).max(36.0),
            _subs: vec![sub],
        });
        cx.notify();
    }
    /// 確定。戻り値は (title, body)
    fn save_popup(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Option<(String, String)> {
        let p = self.popup.take()?;
        let title = p.title.read(cx).value().to_string();
        let body = p.body.read(cx).value().to_string();
        if let Some(vm) = self.vm.as_mut() {
            match p.target {
                Target::Node(i) => {
                    if let Some(n) = vm.nodes.get_mut(i) {
                        n.title = title.clone();
                        n.body = body.clone();
                    }
                }
                Target::Band(i) => {
                    if let Some(n) = vm.bands.get_mut(i) {
                        n.title = title.clone();
                        n.body = body.clone();
                    }
                }
            }
        }
        cx.notify();
        Some((title, body))
    }

    // ---- 自動の操作（計測）。render の中で1フレームに1回 ----
    fn on_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let now = Instant::now();
        let el = |t: Instant| now.duration_since(t).as_secs_f32();
        let (w, h) = self.view_size();
        let track = |this: &mut Self| {
            if let Some(l) = this.last_frame {
                this.intervals.push(now.duration_since(l).as_secs_f64() * 1000.0);
            }
            this.last_frame = Some(now);
        };
        match self.phase {
            Phase::Off | Phase::Done => return false,
            Phase::Wait(t) => {
                if now < t {
                    // 待つ間は描き直さない（時刻が来たらタイマーが起こす）
                    return false;
                }
                stat("auto_start mode=gpui");
                self.phase = if self.auto.contains("scroll") {
                    Phase::ScrollV(now)
                } else if self.auto.contains("drag") {
                    self.start_drag_row(now)
                } else {
                    self.start_popup()
                };
            }
            Phase::ScrollV(t) => {
                track(self);
                let max_y = (HEADH + self.row_at.len() as f32 * ROWH - h).max(0.0);
                if el(t) >= 8.0 {
                    self.flush("scroll_v");
                    self.sy = 0.0;
                    self.phase = Phase::ScrollH(now);
                } else {
                    self.sy = tri(el(t) * 1500.0, max_y);
                }
            }
            Phase::ScrollH(t) => {
                track(self);
                let max_x = (self.total_w - w).max(0.0);
                if el(t) >= 3.0 {
                    self.flush("scroll_h");
                    self.sx = 0.0;
                    self.sy = 0.0;
                    self.phase = if self.auto.contains("drag") { self.start_drag_row(now) } else { self.start_popup() };
                } else {
                    self.sx = tri(el(t) * 1000.0, max_x);
                }
            }
            Phase::DragRow(t) => {
                track(self);
                if el(t) >= 3.0 {
                    self.flush("drag_row");
                    self.drag_end(true);
                    let (start, lr, _) = self.drag_check;
                    let moved = self.row_pos.get(lr).copied().unwrap_or(-1) != start as i64;
                    self.drag_check.2 = usize::from(moved);
                    let c = self.col_order.get(5).copied().unwrap_or(5);
                    self.drag_check.0 = c;
                    self.drag_begin_col(5, self.screen_x(c) + CHARW / 2.0);
                    self.phase = Phase::DragCol(now);
                } else {
                    let y = HEADH + 2.5 * ROWH + (el(t) * 200.0).min(h - 4.0 * ROWH - HEADH);
                    self.drag_move(LEFTW / 2.0, y);
                }
            }
            Phase::DragCol(t) => {
                track(self);
                if el(t) >= 3.0 {
                    self.flush("drag_col");
                    self.drag_end(true);
                    let c = self.drag_check.0;
                    let col_moved = self.col_order.iter().position(|&x| x == c) != Some(5);
                    self.selected = None;
                    let ni = self.add_row();
                    let added = self.alive(ni);
                    self.selected = Some(ni);
                    let del = self.delete_row();
                    let ci = self.add_column();
                    self.selected_col = Some(ci);
                    let delc = self.delete_column();
                    stat(&format!(
                        "drag_result row_moved={} col_moved={col_moved} add_row={added} delete_row={del} add_col={} delete_col={delc}",
                        self.drag_check.2 == 1,
                        ci > 0
                    ));
                    self.phase = if self.auto.contains("popup") { self.start_popup() } else { self.finish() };
                } else {
                    let x = LEFTW + 300.0 + (el(t) * 150.0).min(w - LEFTW - 360.0);
                    self.drag_move(x, HEADH / 2.0);
                }
            }
            Phase::Popup(k, opened) => {
                if !opened {
                    if k >= 20 || self.popup_cand.is_empty() {
                        let ms = self.popup_ms.borrow().clone();
                        stat(&format!("popup mode=gpui open_{}", summarize(&ms).replace("frames=", "n=")));
                        stat(&format!("popup_roundtrip mode=gpui n={k} ok={}/{k}", self.popup_ok));
                        self.phase = self.finish();
                        return self.phase != Phase::Done || self.quit_after_auto;
                    }
                    let i = self.popup_cand.get(k % self.popup_cand.len()).copied().unwrap_or(0);
                    self.selected = Some(i);
                    self.popup_t0.set(Some(Instant::now()));
                    self.open_popup(Target::Node(i), window, cx);
                    self.phase = Phase::Popup(k, true);
                } else {
                    let title = format!("テスト見出し{k}「𠮷野」🌸 ABC");
                    let body = "一行目の詳細\n二行目（全角スペース　入り）\nemoji 👩‍👩‍👧 end".to_string();
                    if let Some(p) = &self.popup {
                        let (t2, b2) = (title.clone(), body.clone());
                        p.title.update(cx, |s, cx| s.set_value(t2, window, cx));
                        p.body.update(cx, |s, cx| s.set_value(b2, window, cx));
                    }
                    let i = self.selected.unwrap_or(0);
                    if let Some((t, b)) = self.save_popup(window, cx)
                        && t == title
                        && b == body
                        && self.vm.as_ref().and_then(|v| v.nodes.get(i)).is_some_and(|n| n.title == title)
                    {
                        self.popup_ok += 1;
                    }
                    self.phase = Phase::Popup(k + 1, false);
                }
            }
        }
        self.clamp_scroll();
        true
    }
    fn start_drag_row(&mut self, now: Instant) -> Phase {
        let start = self.top_row() + 2;
        let lr = self.row_at.get(start).copied().unwrap_or(0);
        self.drag_check = (start, lr, 0);
        self.drag_begin_row(start, HEADH + 2.5 * ROWH);
        Phase::DragRow(now)
    }
    fn start_popup(&mut self) -> Phase {
        let top = self.top_row();
        self.popup_cand.clear();
        for dr in top..(top + 25).min(self.row_at.len()) {
            let lr = self.row_at.get(dr).copied().unwrap_or(0);
            for &i in self.row_nodes.get(lr).map(Vec::as_slice).unwrap_or(&[]) {
                if self.alive(i) {
                    self.popup_cand.push(i);
                }
            }
        }
        Phase::Popup(0, false)
    }
    fn finish(&mut self) -> Phase {
        stat("auto_done mode=gpui");
        if self.quit_after_auto {
            self._tasks.push(gpui_kit::Task::ready(()));
        }
        Phase::Done
    }
    fn flush(&mut self, what: &str) {
        stat(&format!("frames mode=gpui what={what} {}", summarize(&self.intervals)));
        let work = std::mem::take(&mut *self.work.borrow_mut());
        stat(&format!("work mode=gpui what={what} {}", summarize(&work)));
        self.intervals.clear();
        self.last_frame = None;
    }
}

// ---- 描く（canvas の paint の中） ----
struct Painter<'a> {
    o: Point<Pixels>,
    fit: &'a RefCell<HashMap<(SharedString, u32), SharedString>>,
}
impl Painter<'_> {
    fn b(&self, x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(self.o + point(px(x), px(y)), size(px(w.max(0.0)), px(h.max(0.0))))
    }
    fn rect(&self, win: &mut Window, x: f32, y: f32, w: f32, h: f32, f: Hsla) {
        win.paint_quad(fill(self.b(x, y, w, h), f));
    }
    fn rrect(&self, win: &mut Window, x: f32, y: f32, w: f32, h: f32, f: Hsla, s: Option<Hsla>, r: f32, bw: f32) {
        let mut q = fill(self.b(x, y, w, h), f).corner_radii(px(r));
        if let Some(s) = s {
            q = q.border_widths(px(bw)).border_color(s);
        }
        win.paint_quad(q);
    }
    fn text(&self, win: &mut Window, cx: &mut App, s: &str, x: f32, cy: f32, max: f32, color: Hsla, bold: bool) {
        if max <= 4.0 || s.is_empty() {
            return;
        }
        let mut f = font(".SystemUIFont");
        if bold {
            f.weight = FontWeight::SEMIBOLD;
        }
        let key: SharedString = SharedString::from(s.to_string());
        let mw = max as u32;
        let cached = self.fit.borrow().get(&(key.clone(), mw)).cloned();
        let shown = match cached {
            Some(v) => v,
            None => {
                let run = |len| TextRun { len, font: f.clone(), color, background_color: None, underline: None, strikethrough: None };
                let line = win.text_system().shape_line(key.clone(), px(FONT_SIZE), &[run(key.len())], None);
                let v = if f32::from(line.width) <= max {
                    key.clone()
                } else {
                    let mut idx = line.closest_index_for_x(px(max - 12.0)).min(s.len());
                    while idx > 0 && !s.is_char_boundary(idx) {
                        idx -= 1;
                    }
                    SharedString::from(format!("{}…", s.get(..idx).unwrap_or("")))
                };
                let mut c = self.fit.borrow_mut();
                if c.len() > 20_000 {
                    c.clear();
                }
                c.insert((key, mw), v.clone());
                v
            }
        };
        let run = TextRun { len: shown.len(), font: f, color, background_color: None, underline: None, strikethrough: None };
        let line = win.text_system().shape_line(shown, px(FONT_SIZE), &[run], None);
        let _ = line.paint(self.o + point(px(x), px(cy - 8.0)), px(16.0), TextAlign::Left, None, win, cx);
    }
    /// 点線を四角（quad）の並びで描く（TERASTORY_EDGES=quads）。パスの細分化と atlas を使わない
    fn dashed_quads(&self, win: &mut Window, pts: &[(f32, f32)], color: Hsla, y0: f32, y1: f32) {
        for seg in pts.windows(2) {
            let (&(ax, ay), &(bx, by)) = (&seg[0], &seg[1]);
            let Some(((x0, yy0), (x1, yy1))) = clip_y(ax, ay, bx, by, y0, y1) else { continue };
            let (dx, dy) = (x1 - x0, yy1 - yy0);
            let len = (dx * dx + dy * dy).sqrt();
            if len < 0.5 {
                continue;
            }
            if dy.abs() < 0.01 {
                let (l, r) = if x0 < x1 { (x0, x1) } else { (x1, x0) };
                let mut x = l;
                while x < r {
                    self.rect(win, x, yy0 - 0.6, (r - x).min(4.0), 1.2, color);
                    x += 7.0;
                }
            } else {
                let n = (len / 5.0).ceil() as usize;
                for k in 0..=n {
                    let t = k as f32 / n.max(1) as f32;
                    self.rect(win, x0 + dx * t - 0.8, yy0 + dy * t - 0.8, 1.6, 1.6, color);
                }
            }
        }
    }

    /// 点線の折れ線。見えている縦の範囲 [y0, y1] に切ってから描く（画面の外の長い線を点線に刻まない）
    fn dashed(&self, win: &mut Window, pts: &[(f32, f32)], color: Hsla, y0: f32, y1: f32) {
        let mut pb = PathBuilder::stroke(px(1.2)).dash_array(&[px(4.0), px(3.0)]);
        let mut any = false;
        for seg in pts.windows(2) {
            let (&(ax, ay), &(bx, by)) = (&seg[0], &seg[1]);
            let Some(((cx0, cy0), (cx1, cy1))) = clip_y(ax, ay, bx, by, y0, y1) else { continue };
            pb.move_to(self.o + point(px(cx0), px(cy0)));
            pb.line_to(self.o + point(px(cx1), px(cy1)));
            any = true;
        }
        if any && let Ok(path) = pb.build() {
            win.paint_path(path, color);
        }
    }
}

/// 線分を y の範囲に切る（範囲の外なら None）。
fn clip_y(ax: f32, ay: f32, bx: f32, by: f32, y0: f32, y1: f32) -> Option<((f32, f32), (f32, f32))> {
    if (ay < y0 && by < y0) || (ay > y1 && by > y1) {
        return None;
    }
    if (by - ay).abs() < f32::EPSILON {
        return Some(((ax, ay), (bx, by)));
    }
    let at = |y: f32| ax + (bx - ax) * (y - ay) / (by - ay);
    let (mut p, mut q) = ((ax, ay), (bx, by));
    for pt in [&mut p, &mut q] {
        if pt.1 < y0 {
            *pt = (at(y0), y0);
        } else if pt.1 > y1 {
            *pt = (at(y1), y1);
        }
    }
    Some((p, q))
}

fn paint_timeline(this: &Timeline, bounds: Bounds<Pixels>, win: &mut Window, cx: &mut App) {
    let Some(vm) = &this.vm else { return };
    let p = Painter { o: bounds.origin, fit: &this.fit_cache };
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let (sx, sy) = (this.sx, this.sy);
    let white: Hsla = rgb(0xffffff).into();
    let grid: Hsla = rgb(0xececf0).into();
    let sep: Hsla = rgb(0xd1d1d6).into();
    let node_bg: Hsla = rgb(0xf2f2f7).into();
    let node_st: Hsla = rgb(0xc7c7cc).into();
    let text_c: Hsla = rgb(0x1d1d1f).into();
    let muted: Hsla = rgb(0x6e6e73).into();
    let orange: Hsla = rgb(0xff9500).into();
    let purple: Hsla = rgb(0x8e44ec).into();
    let blue: Hsla = rgb(0x0a84ff).into();
    let gray: Hsla = rgb(0x8e8e93).into();
    let band_c: [Hsla; 3] = [rgb(0xe5e5ea).into(), rgb(0xededf2).into(), rgb(0xf7f7fa).into()];
    let ghost = Hsla { a: 0.15, ..blue };
    let nrows = this.row_at.len();
    if nrows == 0 {
        return;
    }
    let r0 = ((sy / ROWH).floor().max(0.0) as usize).min(nrows - 1);
    let r1 = (((sy + h - HEADH) / ROWH).floor().max(0.0) as usize + 1).min(nrows - 1);
    let row_y = |dr: usize| HEADH + dr as f32 * ROWH - sy;
    win.with_content_mask(Some(ContentMask { bounds }), |win| {
        // 本体
        p.rect(win, LEFTW, HEADH, w - LEFTW, h, white);
        for dr in r0..=r1 {
            p.rect(win, LEFTW, row_y(dr + 1), w - LEFTW, 1.0, grid);
        }
        for &c in &this.col_order {
            if c < 3 {
                continue;
            }
            let x = this.screen_x(c) + Timeline::col_w(c) - 1.0;
            if x >= LEFTW && x <= w {
                p.rect(win, x, HEADH, 1.0, h, grid);
            }
        }
        for dr in r0..=r1 {
            let lr = this.row_at.get(dr).copied().unwrap_or(0);
            for &ei in this.row_inter.get(lr).map(Vec::as_slice).unwrap_or(&[]) {
                let Some(e) = vm.interactions.get(ei) else { continue };
                if !this.alive(e.a as usize) || !this.alive(e.b as usize) {
                    continue;
                }
                let a = this.node_rect(e.a as usize);
                let b = this.node_rect(e.b as usize);
                let (l, r) = if a.0 < b.0 { (a, b) } else { (b, a) };
                p.rect(win, l.0 + l.2, a.1 + a.3 / 2.0 - 1.0, r.0 - (l.0 + l.2), 2.0, orange);
            }
        }
        let mut left = Vec::new();
        for dr in r0..=r1 {
            let lr = this.row_at.get(dr).copied().unwrap_or(0);
            for &i in this.row_nodes.get(lr).map(Vec::as_slice).unwrap_or(&[]) {
                if !this.alive(i) {
                    continue;
                }
                let Some(n) = vm.nodes.get(i) else { continue };
                if n.col < 3 {
                    left.push(i);
                    continue;
                }
                let r = this.node_rect(i);
                if r.0 + r.2 < LEFTW - CHARW || r.0 > w {
                    continue;
                }
                paint_node(&p, win, cx, vm, n, r, node_bg, node_st, text_c, purple);
            }
        }
        // 左に固定する列
        p.rect(win, 0.0, HEADH, LEFTW, h, white);
        for dr in r0..=r1 {
            p.rect(win, FIXW[0], row_y(dr + 1), LEFTW - FIXW[0], 1.0, grid);
        }
        for x in [STRIP[1], STRIP[2], FIXW[0], FIXW[0] + FIXW[1], LEFTW] {
            p.rect(win, x - 1.0, HEADH, 1.0, h, grid);
        }
        for bd in &vm.bands {
            let a = this.row_pos.get(bd.row_start as usize).copied().unwrap_or(-1);
            let z = this.row_pos.get(bd.row_end as usize).copied().unwrap_or(-1);
            if a < 0 || z < 0 {
                continue;
            }
            let (top, bot) = (a.min(z) as usize, a.max(z) as usize);
            if bot < r0 || top > r1 {
                continue;
            }
            let lv = bd.level as usize;
            let x = STRIP[lv] + 2.0;
            let bw = STRIP[lv + 1] - STRIP[lv] - 4.0;
            let y0 = row_y(top) + 2.0;
            let y1 = row_y(bot + 1) - 2.0;
            p.rrect(win, x, y0, bw, y1 - y0, band_c[lv], Some(sep), 3.0, 1.0);
            let ty = (y0.max(HEADH) + 11.0).min(y1 - 9.0);
            p.text(win, cx, &bd.title, x + 4.0, ty, bw - 8.0, if lv == 2 { text_c } else { muted }, false);
        }
        for i in left {
            if let Some(n) = vm.nodes.get(i) {
                paint_node(&p, win, cx, vm, n, this.node_rect(i), node_bg, node_st, text_c, purple);
            }
        }
        // 写像のエッジ
        let map_x = this.col_x.get(3).copied().unwrap_or(0.0);
        if !this.dead_col.contains(&3) {
            for e in &vm.map_edges {
                let (ai, bi) = (e.a as usize, e.b as usize);
                if !this.alive(ai) || !this.alive(bi) {
                    continue;
                }
                let ra = vm.nodes.get(ai).and_then(|n| this.row_pos.get(n.row as usize)).copied().unwrap_or(-1);
                let rb = vm.nodes.get(bi).and_then(|n| this.row_pos.get(n.row as usize)).copied().unwrap_or(-1);
                if ra.max(rb) < r0 as i64 || ra.min(rb) > r1 as i64 {
                    continue;
                }
                let a = this.node_rect(ai);
                let b = this.node_rect(bi);
                let cl = |x: f32| x.max(LEFTW);
                let (ya, yb) = (a.1 + a.3 / 2.0, b.1 + b.3 / 2.0);
                let pts = [
                    (cl(a.0), ya),
                    (cl(map_x - sx + FIXW[3]), ya),
                    (cl(map_x - sx), yb),
                    (b.0 + b.2, yb),
                ];
                let c = if e.blue { blue } else { gray };
                match this.edges_mode {
                    EdgesMode::Path => p.dashed(win, &pts, c, HEADH - 2.0, h + 2.0),
                    EdgesMode::Quads => p.dashed_quads(win, &pts, c, HEADH - 2.0, h + 2.0),
                    EdgesMode::None => {}
                }
            }
        }
        // 見出し
        p.rect(win, 0.0, 0.0, w, HEADH, rgb(0xf5f5f7).into());
        p.rect(win, 0.0, HEADH - 1.0, w, 1.0, sep);
        for &c in &this.col_order {
            let x = this.screen_x(c);
            let cw = Timeline::col_w(c);
            if c >= 3 && (x + cw < LEFTW || x > w) {
                continue;
            }
            let Some(col) = vm.columns.get(c) else { continue };
            if Some(c) == this.selected_col {
                p.rrect(win, x + 1.0, 2.0, cw - 2.0, HEADH - 4.0, ghost, None, 4.0, 0.0);
            }
            if col.kind == ColumnKind::Character {
                p.rrect(win, x + 7.0, HEADH / 2.0 - 5.0, 10.0, 10.0, hex(&col.color), None, 5.0, 0.0);
                p.text(win, cx, &col.title, x + 22.0, HEADH / 2.0, cw - 28.0, text_c, true);
            } else {
                p.text(win, cx, tr(&col.title), x + 8.0, HEADH / 2.0, cw - 12.0, text_c, true);
            }
        }
        p.rect(win, LEFTW - 1.0, 0.0, 1.0, HEADH, sep);
        // 重ね描き
        if let Some(i) = this.selected.filter(|&i| this.alive(i)) {
            let r = this.node_rect(i);
            p.rrect(win, r.0 - 2.0, r.1 - 2.0, r.2 + 4.0, r.3 + 4.0, Hsla::transparent_black(), Some(blue), 5.0, 2.0);
        }
        match this.drag {
            Some(Drag::Row { to, y, .. }) => {
                p.rrect(win, 0.0, y - ROWH / 2.0, w, ROWH, ghost, Some(blue), 0.0, 1.0);
                p.rect(win, 0.0, row_y(to) - 1.5, w, 3.0, blue);
            }
            Some(Drag::Col { to, x, .. }) => {
                p.rrect(win, x - CHARW / 2.0, 0.0, CHARW, h, ghost, Some(blue), 0.0, 1.0);
                let lx = this.col_order.get(to).map_or(this.total_w - sx, |&c| this.screen_x(c));
                p.rect(win, lx - 1.5, 0.0, 3.0, h, blue);
            }
            None => {}
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn paint_node(
    p: &Painter,
    win: &mut Window,
    cx: &mut App,
    vm: &ViewModel,
    n: &terastory_core::layout::Node,
    r: (f32, f32, f32, f32),
    node_bg: Hsla,
    node_st: Hsla,
    text_c: Hsla,
    purple: Hsla,
) {
    let (fill_c, stroke_c) = if n.kind == NodeKind::Character {
        let c = vm.columns.get(n.col as usize).map(|c| hex(&c.color)).unwrap_or(node_st);
        (Hsla { a: 0.13, ..c }, c)
    } else {
        (node_bg, node_st)
    };
    p.rrect(win, r.0, r.1, r.2, r.3, fill_c, Some(stroke_c), 4.0, 1.0);
    let mut bw = 0.0;
    if !n.badge.is_empty() {
        bw = (n.badge.len() as f32 * 6.5 + 10.0).min(r.2 / 2.0);
        p.rrect(win, r.0 + r.2 - bw - 2.0, r.1 + 3.0, bw, r.3 - 6.0, purple, None, 6.0, 0.0);
        p.text(win, cx, &n.badge, r.0 + r.2 - bw + 3.0, r.1 + r.3 / 2.0, bw - 8.0, rgb(0xffffff).into(), false);
    }
    p.text(win, cx, &n.title, r.0 + 5.0, r.1 + r.3 / 2.0, r.2 - 10.0 - bw, text_c, false);
}

fn button(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .px_2()
        .py_0p5()
        .border_1()
        .border_color(rgb(0xc7c7cc))
        .rounded_md()
        .bg(rgb(0xffffff))
        .child(label)
}

impl Render for Timeline {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let measuring = !matches!(self.phase, Phase::Off | Phase::Done | Phase::Wait(_) | Phase::Popup(..));
        self.render_started.set(Some(Instant::now()));
        if !self.first_done {
            self.first_done = true;
            let launch = self.measure_launch;
            let main_started = self.main_started;
            let render_ms = main_started.elapsed().as_secs_f64() * 1000.0;
            let has_vm = self.vm.is_some();
            window.on_next_frame(move |_, _| {
                let since = launch.map_or("NA".into(), |l| format!("{:.1}", now_ms() - l));
                stat(&format!(
                    "first_paint mode={} since_launch_ms={since} first_render_since_main_ms={render_ms:.1} since_main_ms={:.1} version_shown=v{}",
                    if has_vm { "gpui" } else { "gpui-empty" },
                    main_started.elapsed().as_secs_f64() * 1000.0,
                    terastory_core::VERSION
                ));
            });
            if !self.auto.is_empty() && self.vm.is_some() {
                let delay = env("TERASTORY_AUTO_DELAY_MS").and_then(|v| v.parse().ok()).unwrap_or(0);
                self.phase = Phase::Wait(Instant::now() + Duration::from_millis(delay));
                // 待っている間は描き直さないので、時刻が来たら起こす
                self._tasks.push(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(Duration::from_millis(delay + 5)).await;
                    let _ = this.update(cx, |_, cx| cx.notify());
                }));
            }
        }
        if self.on_frame(window, cx) {
            window.request_animation_frame();
        }
        // 確認用: 起動時に指定の行へスクロールし、その行の項目のポップアップを開く（TERASTORY_START_ROW・TERASTORY_OPEN_POPUP）
        if let Some(row) = self.start_row.take() {
            self.sy = row as f32 * ROWH;
            if env("TERASTORY_OPEN_POPUP").is_some() {
                let lr = self.row_at.get(row + 2).copied().unwrap_or(0);
                if let Some(i) = self.row_nodes.get(lr).and_then(|v| v.first()).copied() {
                    self.selected = Some(i);
                    self.open_popup(Target::Node(i), window, cx);
                }
            }
        }
        if self.phase == Phase::Done && self.quit_after_auto {
            self.quit_after_auto = false;
            self._tasks.push(cx.spawn(async move |_, cx| {
                cx.background_executor().timer(Duration::from_secs(15)).await;
                cx.update(|cx| cx.quit());
            }));
        }

        let entity = cx.entity();
        let bounds_cell = self.bounds.clone();
        let started = self.render_started.clone();
        let work = self.work.clone();
        let popup_t0 = self.popup_t0.clone();
        let popup_ms = self.popup_ms.clone();
        let rows = self.row_at.len();
        let timeline = canvas(
            move |b, _, _| bounds_cell.set(b),
            move |b, _, win, cx| {
                // 描く間だけ view を借りる（Context は App に deref する）
                entity.update(cx, |this, cx| paint_timeline(this, b, win, cx));
                if measuring && let Some(t) = started.take() {
                    work.borrow_mut().push(t.elapsed().as_secs_f64() * 1000.0);
                }
                if let Some(t) = popup_t0.take() {
                    popup_ms.borrow_mut().push(t.elapsed().as_secs_f64() * 1000.0);
                }
            },
        )
        .size_full();

        let popup = self.popup.as_ref().map(|p| {
            div()
                .absolute()
                .left(px(p.x))
                .top(px(p.y))
                .w(px(340.0))
                .p_2()
                .gap_1()
                .flex()
                .flex_col()
                .bg(rgb(0xffffff))
                .border_1()
                .border_color(rgb(0xc7c7cc))
                .rounded_lg()
                .shadow_lg()
                .child(div().text_xs().text_color(rgb(0x6e6e73)).child(tr("title")))
                .child(Input::new(&p.title))
                .child(div().text_xs().text_color(rgb(0x6e6e73)).child(tr("details")))
                .child(Textarea::new(&p.body).h(px(110.0)))
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(button("pcancel", tr("cancel")).on_click(cx.listener(|this, _, _, cx| {
                            this.popup = None;
                            cx.notify();
                        })))
                        .child(button("psave", tr("save")).on_click(cx.listener(|this, _, window, cx| {
                            this.save_popup(window, cx);
                        }))),
                )
        });

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x1d1d1f))
            .text_size(px(13.0))
            .child(
                div()
                    .h(px(36.0))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .bg(rgb(0xf5f5f7))
                    .border_b_1()
                    .border_color(rgb(0xd1d1d6))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("terastory S0"))
                    .child(button("add-row", tr("addRow")).on_click(cx.listener(|this, _, _, cx| {
                        this.add_row();
                        cx.notify();
                    })))
                    .child(button("del-row", tr("delRow")).on_click(cx.listener(|this, _, _, cx| {
                        this.delete_row();
                        cx.notify();
                    })))
                    .child(button("add-col", tr("addCol")).on_click(cx.listener(|this, _, _, cx| {
                        this.add_column();
                        cx.notify();
                    })))
                    .child(button("del-col", tr("delCol")).on_click(cx.listener(|this, _, _, cx| {
                        this.delete_column();
                        cx.notify();
                    })))
                    .child(div().flex_1())
                    .child(div().text_color(rgb(0x6e6e73)).child(format!("{} · {rows} rows · gpui", self.status)))
                    .child(div().text_color(rgb(0x6e6e73)).child(format!("v{}", terastory_core::VERSION))),
            )
            .child(
                div()
                    .id("timeline")
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .on_scroll(cx.listener(|this, ev: &ScrollEvent, _, cx| {
                        let d = ev.delta.pixel_delta(px(ROWH));
                        this.sx -= f32::from(d.x);
                        this.sy -= f32::from(d.y);
                        this.clamp_scroll();
                        cx.notify();
                    }))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, ev: &MouseDownEvent, _, _| {
                        let (x, y) = (f32::from(ev.position.x), f32::from(ev.position.y));
                        this.pending = Some(Pending { x0: x, y0: y, hit: this.hit(x, y) });
                    }))
                    .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                        let (x, y) = (f32::from(ev.position.x), f32::from(ev.position.y));
                        if let Some(pd) = &this.pending
                            && this.drag.is_none()
                        {
                            let h = pd.hit;
                            if (y - pd.y0).abs() > 4.0 && !h.head && matches!(h.col, Some(1 | 2)) {
                                if let Some(dr) = h.dr {
                                    this.drag_begin_row(dr, h.y);
                                }
                            } else if (x - pd.x0).abs() > 4.0 && h.head && h.col.is_some_and(|c| c >= 5) {
                                if let Some(di) = h.di {
                                    this.drag_begin_col(di, h.x);
                                }
                            }
                        }
                        if this.drag.is_some() {
                            let b = this.bounds.get();
                            this.drag_move(x - f32::from(b.origin.x), y - f32::from(b.origin.y));
                            cx.notify();
                        }
                    }))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _ev: &MouseUpEvent, window, cx| {
                        if this.drag.is_some() {
                            this.drag_end(true);
                            this.pending = None;
                            cx.notify();
                            return;
                        }
                        let Some(pd) = this.pending.take() else { return };
                        let h = pd.hit;
                        if h.head {
                            this.selected_col = h.col;
                            this.selected = None;
                        } else if let Some(i) = h.node {
                            this.selected = Some(i);
                            this.selected_col = h.col;
                            this.open_popup(Target::Node(i), window, cx);
                        } else if let Some(b) = h.band {
                            this.open_popup(Target::Band(b), window, cx);
                        } else {
                            this.selected = None;
                        }
                        cx.notify();
                    }))
                    .child(timeline),
            )
            .children(popup)
    }
}

fn main() {
    let main_started = Instant::now();
    let mode = env("TERASTORY_RENDER").unwrap_or_else(|| "timeline".into());
    let vm = if mode == "empty" {
        None
    } else {
        let t = Instant::now();
        let dir = env("TERASTORY_S0_DATA").unwrap_or_default();
        match terastory_core::sample::read_folder(std::path::Path::new(&dir)) {
            Ok(work) => {
                let read_ms = t.elapsed().as_secs_f64() * 1000.0;
                let t = Instant::now();
                let vm = terastory_core::layout::layout_by_audience(&work);
                stat(&format!(
                    "core read_ms={read_ms:.1} layout_ms={:.1} rows={} nodes={}",
                    t.elapsed().as_secs_f64() * 1000.0,
                    vm.rows,
                    vm.nodes.len()
                ));
                Some(vm)
            }
            Err(e) => {
                eprintln!("s0-gpui: {e}");
                None
            }
        }
    };
    let on_top = env("TERASTORY_ON_TOP").is_some();
    let w: f32 = env("TERASTORY_WIN_W").and_then(|v| v.parse().ok()).unwrap_or(1400.0);
    let h: f32 = env("TERASTORY_WIN_H").and_then(|v| v.parse().ok()).unwrap_or(900.0);
    let mut vm = Some(vm);
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(40.0), px(60.0)), size(px(w), px(h))))),
            focus: false,
            kind: if on_top { WindowKind::PopUp } else { WindowKind::Normal },
            titlebar: Some(TitlebarOptions {
                title: Some(format!("terastory S0 (GPUI) v{}", terastory_core::VERSION).into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let vm = vm.take().flatten();
        gpui_kit::open_window(options, cx, move |window, cx| cx.new(|cx| Timeline::new(vm, main_started, window, cx)))
            .detach_and_log_err(cx);
    });
}
