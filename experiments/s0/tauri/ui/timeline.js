'use strict';
// S0 の Tauri の試作: タイムライン（docs/steps/S0.md の 1〜4、R-052・R-053）。素の JavaScript。
//
// 向き（Layout。R-052）: Horizontal（既定。時間は左→右、レーンは上→下）と Vertical（時間は上→下、レーンは左→右）。
// 配置は論理の座標（t 軸＝時間のスロット、l 軸＝レーン）で計算し、R()・P()・cxy() で画面の x・y に写す
// （描くコードは向きごとに分けない）。「行」（rowAt・rowPos）は時間のスロット、「列」（laneOrder）はレーンの意味。
// レーンの方向のスクロールでは、Audience の3レーンと Mapping の帯（レーン 0〜3）を固定する（帯を画面に残すため）。
//
// 写像（R-053。docs/ui-mapping-visibility.md）: 線は Mapping の帯の中だけに描く。帯の Audience 側の辺に写像元
// （Shot・Understanding）の位置、Stage 側の辺に写像先（World・人物）の位置のポートを置き、曲線で結ぶ。
// 表示（Mappings）: Differences（既定。同じ時間位置の same は帯の中の短い印と数だけ）・Selection（選択・ホバー中の
// 項目の写像だけ）・All（全部を薄く）。種類と説明はタイムラインに出さず、ポップアップにだけ出す。
//
// 描き方（TERASTORY_RENDER・?render=）:
//   svg     … 見えている範囲だけを1枚の SVG に描く（要素は使い回す。仮想化）
//   svgfull … 全部のスロットを SVG に描いておき、時間の方向のスクロールは transform だけを変える
//   canvas  … 見えている範囲を Canvas 2D に描く
//   empty   … 空の窓（版の表示だけ）
// 3つの描き方は同じ「描く命令の列」（ops）を作り、描く所だけを替える（比較を公平にするため）。
// 計測（TERASTORY_MEASURE / TERASTORY_AUTO）は合成の OS のイベントを使わず、この中のタイマーで行う。
// 作品のデータは textContent・属性として入れ、HTML として解釈しない（PLAN §5）。
//
// Tauri の外（ブラウザーで ui/ を静的に開いたとき）は、同じフォルダの view-realistic.json・view-stress.json
// （`terastory layout <作品> --json <出力>`）を読む。画面の確認用（docs/s0/user-check.md）。

// 画面の文言の辞書（GUI は英語。R-032。製品では ui/strings/en.json に集める）
const STR = {
  'col.divisions': 'Acts / Chapters / Scenes', 'col.shots': 'Shots', 'col.understanding': 'Understanding',
  'col.mapping': 'Mapping', 'col.world': 'World', 'strip.0': 'Acts', 'strip.1': 'Chapters', 'strip.2': 'Scenes',
  addRow: 'Add Row', delRow: 'Delete Row', addCol: 'Add Character', delCol: 'Delete Character',
  title: 'Title', details: 'Details', kind: 'Kind', audience: 'Audience', stage: 'Stage', save: 'Save', cancel: 'Cancel',
  newShot: 'New shot', newCharacter: 'New character', ready: 'Ready', rows: 'time slots', mappingsN: 'mappings',
  loading: 'Loading…', error: 'Error',
  layout: 'Layout', vertical: 'Vertical', horizontal: 'Horizontal', layoutTip: 'Switch the time axis (⌘⇧L)',
  mappings: 'Mappings', differences: 'Differences', selection: 'Selection', all: 'All',
  mapsTip: 'Differences: hide mappings that stay at the same time position',
  sample: 'Sample', realistic: 'Realistic', stress: 'Stress',
  'kind.same': 'Same', 'kind.appearance': 'Appearance', 'kind.misread': 'Misread', 'kind.hidden': 'Hidden',
  'kind.reveal': 'Reveal', 'kind.irony': 'Irony',
};
const t = (k) => STR[k] ?? k;
const MAP_KINDS = ['same', 'appearance', 'misread', 'hidden', 'reveal', 'irony'];

// Tauri の invoke。無ければ静的な JSON を読む代わり（画面の確認用）
const TAURI = window.__TAURI__ && window.__TAURI__.core;
const invoke = TAURI ? TAURI.invoke : staticInvoke;
async function staticInvoke(cmd, args) {
  const q = new URLSearchParams(location.search);
  switch (cmd) {
    case 'config':
      return { version: q.get('v') || 'static', render: 'svg', measure_launch_ms: null, auto: '', auto_delay_ms: 0,
        snapshot: null, quit_after_auto: false, since_main_ms: 0 };
    case 'load_view': {
      const name = args && args.sample === 'stress' ? 'stress' : 'realistic';
      const r = await fetch(`view-${name}.json`);
      if (!r.ok) throw new Error(`view-${name}.json: ${r.status}`);
      return await r.arrayBuffer();
    }
    case 'update_item': return { id: args.id, title: args.title, body: args.body };
    case 'log': console.log(args.line); return null;
    default: return null;
  }
}
const log = (line) => Promise.resolve(invoke('log', { line })).catch(() => {});

// 向きごとの寸法（TS: スロットの長さ、HEAD: レーン名の帯の厚さ、lanes: 固定のレーン 0〜4 の幅、CHAR: 人物のレーン、
// strips: Acts/Chapters/Scenes のレーンの中の3つの帯の境、stub: 画面外へ向かう写像の短い線の長さ）
const GEOM = {
  vertical: { TS: 30, HEAD: 34, lanes: [200, 170, 170, 150, 130], CHAR: 120, strips: [0, 40, 80, 200], stub: 40 },
  horizontal: { TS: 110, HEAD: 150, lanes: [66, 28, 28, 84, 28], CHAR: 28, strips: [0, 22, 44, 66], stub: 70 },
};
let horiz = true, G = GEOM.horizontal, FIXL = 0; // FIXL: 固定するレーン（Audience の3つと Mapping の帯）の合計の幅
const NFIX = 4; // 固定するレーンの数（レーン 0〜3）
// 論理の座標（t, l）→ 画面の座標
const P = (tt, l) => (horiz ? `${tt} ${l}` : `${l} ${tt}`);
const cxy = (tt, l) => (horiz ? { x: tt, y: l } : { x: l, y: tt });
function R(tt, l, tw, lw) { return horiz ? { x: tt, y: l, w: tw, h: lw } : { x: l, y: tt, w: lw, h: tw }; }
const getT = () => (horiz ? vp.scrollLeft : vp.scrollTop);
const getL = () => (horiz ? vp.scrollTop : vp.scrollLeft);
function setT(v) { if (horiz) vp.scrollLeft = v; else vp.scrollTop = v; }
function setL(v) { if (horiz) vp.scrollTop = v; else vp.scrollLeft = v; }
const viewT = () => (horiz ? vp.clientWidth : vp.clientHeight);
const viewL = () => (horiz ? vp.clientHeight : vp.clientWidth);

const FONT = '12px -apple-system, BlinkMacSystemFont, "Hiragino Sans", "Segoe UI", "Noto Sans CJK JP", sans-serif';
const C = {
  bg: '#ffffff', grid: '#ececf0', sep: '#d1d1d6', node: '#f2f2f7', nodeStroke: '#c7c7cc', text: '#1d1d1f',
  muted: '#6e6e73', gray: '#8e8e93', blue: '#0a84ff', purple: '#8e44ec', orange: '#ff9500', head: '#f5f5f7',
  sel: '#0a84ff', band: ['#e5e5ea', '#ededf2', '#f7f7fa'], ghost: 'rgba(10,132,255,0.15)', bandBg: '#f8f8fb',
  cross: 'rgba(10,132,255,0.07)',
};

let cfg, vm;
let laneOrder = [];   // 表示の順のレーン（vm.columns の添字）
let laneOff = [];     // レーン → 内容の座標の l（固定のレーンは画面の l と同じ）
let totalL = 0;
let rowAt = [];       // 表示のスロット → 論理の行
let rowPos = [];      // 論理の行 → 表示のスロット（削除した行は -1）
let rowNodes = [];    // 論理の行 → ノードの添字
let rowInter = [];    // 論理の行 → 相互作用のエッジの添字
let slotOf = [];      // 表示のスロット → その時間位置の Audience の項目のスロット（同じ時間位置の判定）
let cellNode = new Map();
let deadCol = new Set();
let nodeEdges = new Map(); // ノード → 写像のエッジの添字
let mapMark = [];     // stage のノード → 1: Understanding からの写像あり、2: Shot からの写像あり
let offA = [], offB = []; // 写像のポートの時間の方向のずらし（同じ項目の写像を並べる）
let selected = -1, selectedCol = -1, selectedEdge = -1, drag = null, pending = null;
let hoverNode = -1, hoverEdge = -1, hoverSlot = -1;
let mapMode = 'differences', sampleName = 'realistic';
let drawnEdges = [];  // 直近に描いた写像（当たり判定用）{ ei, g }
let lastDrawn = '';
let lastPointer = { x: 300, y: 120 };

const vp = document.getElementById('vp');
const spacer = document.getElementById('spacer');
const layer = document.getElementById('layer');
const statusEl = document.getElementById('status');

// ---- 文字の幅（Canvas の measureText。SVG でも同じ値を使う） ----
const mctx = document.createElement('canvas').getContext('2d');
mctx.font = FONT;
const fitCache = new Map();
function fit(s, w) {
  if (w <= 8) return '';
  const key = w + '\u0000' + s;
  let r = fitCache.get(key);
  if (r !== undefined) return r;
  if (mctx.measureText(s).width <= w) r = s;
  else {
    const cs = Array.from(s); // サロゲートペア（𠮷・絵文字）を割らない
    let lo = 0, hi = cs.length;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (mctx.measureText(cs.slice(0, mid).join('') + '…').width <= w) lo = mid; else hi = mid - 1;
    }
    r = cs.slice(0, lo).join('') + '…';
  }
  if (fitCache.size > 20000) fitCache.clear();
  fitCache.set(key, r);
  return r;
}

// ---- 配置の準備 ----
function laneSize(c) { return c < 5 ? G.lanes[c] : G.CHAR; }
function recalcLanes() {
  laneOff = new Array(vm.columns.length).fill(-1);
  let l = 0;
  for (const c of laneOrder) { laneOff[c] = l; l += laneSize(c); }
  totalL = l;
  FIXL = G.lanes[0] + G.lanes[1] + G.lanes[2] + G.lanes[3];
}
const isAud = (n) => n.col === 1 || n.col === 2;
function recalcRows() {
  rowPos = new Array(rowNodes.length).fill(-1);
  rowAt.forEach((lr, dr) => { rowPos[lr] = dr; });
  slotOf = new Array(rowAt.length);
  let cur = -1;
  for (let dr = 0; dr < rowAt.length; dr++) {
    if (rowNodes[rowAt[dr]].some((i) => isAud(vm.nodes[i]) && !vm.nodes[i].dead)) cur = dr;
    slotOf[dr] = cur;
  }
  recalcPorts();
}
// 同じ項目に複数の写像があれば、ポートを時間の方向に少しずつずらす（相手の位置の順）
function recalcPorts() {
  offA = new Array(vm.map_edges.length).fill(0);
  offB = new Array(vm.map_edges.length).fill(0);
  const spread = (list, key, out) => {
    if (list.length < 2) return;
    const s = list.slice().sort((x, y) => key(x) - key(y));
    const step = Math.min(5, (G.TS * 0.6) / s.length);
    s.forEach((ei, k) => { out[ei] = (k - (s.length - 1) / 2) * step; });
  };
  for (const [ni, list] of nodeEdges) {
    if (isAud(vm.nodes[ni])) spread(list, (ei) => rowPos[vm.nodes[vm.map_edges[ei].a].row], offB);
    else spread(list, (ei) => rowPos[vm.nodes[vm.map_edges[ei].b].row], offA);
  }
}
function resizeSpacer() {
  const tLen = G.HEAD + rowAt.length * G.TS;
  spacer.style.width = (horiz ? tLen : totalL) + 'px';
  spacer.style.height = (horiz ? totalL : tLen) + 'px';
}
function indexModel() {
  cellNode = new Map(); deadCol = new Set(); nodeEdges = new Map(); mapMark = [];
  rowNodes = Array.from({ length: vm.rows }, () => []);
  rowInter = Array.from({ length: vm.rows }, () => []);
  vm.nodes.forEach((n, i) => { rowNodes[n.row].push(i); cellNode.set(n.row * 4096 + n.col, i); });
  vm.interactions.forEach((e, i) => { rowInter[vm.nodes[e.a].row].push(i); });
  vm.map_edges.forEach((e, i) => {
    for (const n of [e.a, e.b]) {
      let l = nodeEdges.get(n);
      if (!l) nodeEdges.set(n, (l = []));
      l.push(i);
    }
    mapMark[e.a] = (mapMark[e.a] || 0) | (e.blue ? 1 : 2);
  });
  laneOrder = vm.columns.map((_, i) => i);
  rowAt = Array.from({ length: vm.rows }, (_, i) => i);
  selected = selectedCol = selectedEdge = hoverNode = hoverEdge = hoverSlot = -1;
  recalcLanes(); recalcRows(); resizeSpacer();
}
const alive = (i) => { const n = vm.nodes[i]; return n && !n.dead && !deadCol.has(n.col) && rowPos[n.row] >= 0; };
const edgeAlive = (e) => alive(e.a) && alive(e.b);
function laneS(c, sl) { return c < NFIX ? laneOff[c] : laneOff[c] - sl; }
function slotS(dr, st) { return G.HEAD + dr * G.TS - st; }
function nodeRect(i, st, sl) {
  const n = vm.nodes[i];
  return R(slotS(rowPos[n.row], st) + 3, laneS(n.col, sl) + 3, G.TS - 6, laneSize(n.col) - 6);
}
function nodeStyle(n) {
  if (n.kind === 'character') {
    const col = vm.columns[n.col];
    return { fill: col.color + '22', stroke: col.color };
  }
  return { fill: C.node, stroke: C.nodeStroke };
}
// 写像の両端の表示のスロット（ra: stage、rb: audience）
function edgeRows(e) { return [rowPos[vm.nodes[e.a].row], rowPos[vm.nodes[e.b].row]]; }

// ---- 写像の線の形（帯の中だけ） ----
// g: 'full' 両端を結ぶ線 / 'b' Audience の端だけ見えている / 'a' Stage の端だけ見えている（短い線と矢印）。
// 両端が帯の厚さより離れているときは、端から帯の中の「走る線」へ曲がり、時間の方向に進んでから曲がって戻る
// （長い線が帯の辺に沿って寝て、ポートに重なるのを避ける）。走る線は写像ごとに少しずらす（重なりを減らす）
function runLine(ei, l0, l1) { return (l0 + l1) / 2 + (((ei * 7) % 5) - 2) * (l1 - l0) * 0.09; }
function edgePath(g, tB, tA, l0, l1, mm) {
  const m = mm ?? (l0 + l1) / 2;
  if (g === 'full') {
    const dt = tA - tB;
    if (Math.abs(dt) <= l1 - l0) return `M${P(tB, l0)}C${P(tB, m)} ${P(tA, m)} ${P(tA, l1)}`;
    const sg = Math.sign(dt), r0 = m - l0, r1 = l1 - m;
    return `M${P(tB, l0)}Q${P(tB, m)} ${P(tB + sg * r0, m)}L${P(tA - sg * r1, m)}Q${P(tA, m)} ${P(tA, l1)}`;
  }
  const [tp, lp, tq] = g === 'b' ? [tB, l0, tA] : [tA, l1, tB];
  const dir = tq >= tp ? 1 : -1, tip = tp + dir * G.stub;
  return `M${P(tp, lp)}Q${P(tp, m)} ${P(tip, m)}M${P(tip - dir * 5, m - 3)}L${P(tip, m)}L${P(tip - dir * 5, m + 3)}`;
}
function portPath(tt, l, dir) { return `M${P(tt - 3, l + dir * 1.5)}L${P(tt + 3, l + dir * 1.5)}`; }
// 2次ベジエの点の列（当たり判定用）
function quadPts(pts, a, c, b, n) {
  for (let k = 0; k <= n; k++) {
    const u = k / n, v = 1 - u;
    pts.push([v * v * a[0] + 2 * v * u * c[0] + u * u * b[0], v * v * a[1] + 2 * v * u * c[1] + u * u * b[1]]);
  }
}
function edgeSamples(g, tB, tA, l0, l1, mm) {
  const m = mm ?? (l0 + l1) / 2, pts = [];
  if (g === 'full') {
    const dt = tA - tB;
    if (Math.abs(dt) <= l1 - l0) {
      for (let k = 0; k <= 16; k++) {
        const u = k / 16, v = 1 - u;
        pts.push([tB + dt * (3 * u * u - 2 * u * u * u), v * v * v * l0 + 3 * v * u * (v + u) * m + u * u * u * l1]);
      }
    } else {
      const sg = Math.sign(dt);
      quadPts(pts, [tB, l0], [tB, m], [tB + sg * (m - l0), m], 6);
      quadPts(pts, [tA - sg * (l1 - m), m], [tA, m], [tA, l1], 6);
    }
  } else {
    const [tp, lp, tq] = g === 'b' ? [tB, l0, tA] : [tA, l1, tB];
    quadPts(pts, [tp, lp], [tp, m], [tp + (tq >= tp ? 1 : -1) * G.stub, m], 8);
  }
  return pts;
}
function edgeEnds(ei, st) {
  const e = vm.map_edges[ei];
  const [ra, rb] = edgeRows(e);
  return [slotS(rb, st) + G.TS / 2 + offB[ei], slotS(ra, st) + G.TS / 2 + offA[ei], ra, rb];
}
function activeEdges() {
  const s = new Set();
  for (const n of [hoverNode, selected]) if (n >= 0) for (const ei of nodeEdges.get(n) || []) s.add(ei);
  for (const ei of [hoverEdge, selectedEdge]) if (ei >= 0) s.add(ei);
  return [...s].filter((ei) => edgeAlive(vm.map_edges[ei]));
}

// ---- 描く命令の列 ----
// op: {t:'rect',x,y,w,h,f,s,r,sw,L} {t:'path',d,s,w,dash,o,L} {t:'text',x,y,s,f,b,L} {t:'circle',x,y,r,f,L}
//     {t:'node',x,y,w,h,f,s,text,badge,L}
// L はレイヤー（0 本体と写像の帯・1 固定の Audience のレーン・3 レーン名の帯）。svgfull ではレイヤーごとに分ける
function buildOps(st, sl, VT, VL, r0, r1, full) {
  const ops = [];
  const TS = G.TS, HEAD = G.HEAD;
  const tEnd = full ? HEAD + rowAt.length * TS : VT;
  const lMax = full ? Math.max(VL, totalL - sl) : VL;
  const vis = (c) => { const s = laneS(c, sl); return s + laneSize(c) > FIXL && s < lMax; };
  const ta = slotS(r0, st), tb = slotS(r1 + 1, st);
  // 0: 本体（Mapping の帯・World・人物のレーン）
  ops.push({ t: 'rect', ...R(HEAD, FIXL, tEnd - HEAD, lMax - FIXL), f: C.bg, L: 0 });
  let d = '';
  for (let dr = r0; dr <= r1; dr++) { const tt = slotS(dr + 1, st) - 0.5; d += `M${P(tt, FIXL)}L${P(tt, lMax)}`; }
  for (const c of laneOrder) {
    if (c < NFIX || !vis(c)) continue;
    const ll = laneS(c, sl) + laneSize(c) - 0.5;
    d += `M${P(ta, ll)}L${P(tb, ll)}`;
  }
  ops.push({ t: 'path', d, s: C.grid, w: 1, L: 0 });
  const mapsOn = !deadCol.has(3);
  // 相互作用（人物のレーンの間のオレンジの線。時間のスロットの中央）
  for (let dr = r0; dr <= r1; dr++) {
    for (const ei of rowInter[rowAt[dr]] || []) {
      const e = vm.interactions[ei];
      if (!alive(e.a) || !alive(e.b)) continue;
      let p = vm.nodes[e.a], q = vm.nodes[e.b];
      if (laneS(p.col, sl) > laneS(q.col, sl)) [p, q] = [q, p];
      const tc = slotS(dr, st) + TS / 2;
      ops.push({ t: 'path', d: `M${P(tc, laneS(p.col, sl) + laneSize(p.col) - 3)}L${P(tc, laneS(q.col, sl) + 3)}`, s: C.orange, w: 2, L: 0 });
    }
  }
  const leftOps = [];
  for (let dr = r0; dr <= r1; dr++) {
    for (const i of rowNodes[rowAt[dr]]) {
      if (!alive(i)) continue;
      const n = vm.nodes[i];
      if (n.col >= NFIX && !vis(n.col)) continue;
      const st_ = nodeStyle(n);
      const o = { t: 'node', ...nodeRect(i, st, sl), f: st_.fill, s: st_.stroke, text: n.title, badge: n.badge, L: n.col < NFIX ? 1 : 0 };
      if (n.col < NFIX) { leftOps.push(o); continue; }
      ops.push(o);
      // 写像先の印（帯に面した側。Understanding からならブルー、Shot からならグレー）
      const mk = mapMark[i];
      if (mk && mapsOn) {
        const tc = slotS(dr, st) + TS / 2, lm = laneS(n.col, sl) + 3;
        const both = mk === 3;
        if (mk & 1) ops.push({ t: 'circle', ...cxy(tc - (both ? 4 : 0), lm), r: 2.5, f: C.blue, L: 0 });
        if (mk & 2) ops.push({ t: 'circle', ...cxy(tc + (both ? 4 : 0), lm), r: 2.5, f: C.gray, L: 0 });
      }
    }
  }
  // 1: 固定するレーン（Audience の3つと Mapping の帯。背景で本体を隠す）
  ops.push({ t: 'rect', ...R(HEAD, 0, tEnd - HEAD, FIXL), f: C.bg, L: 1 });
  d = '';
  const s3 = G.strips[3];
  for (let dr = r0; dr <= r1; dr++) { const tt = slotS(dr + 1, st) - 0.5; d += `M${P(tt, s3)}L${P(tt, FIXL)}`; }
  for (const ll of [G.strips[1], G.strips[2], s3, s3 + G.lanes[1], s3 + G.lanes[1] + G.lanes[2]]) d += `M${P(ta, ll - 0.5)}L${P(tb, ll - 0.5)}`;
  ops.push({ t: 'path', d, s: C.grid, w: 1, L: 1 });
  for (const b of vm.bands) {
    if (b.dead) continue;
    const a = rowPos[b.row_start], z = rowPos[b.row_end];
    if (a < 0 || z < 0) continue;
    const top = Math.min(a, z), bot = Math.max(a, z);
    if (bot < r0 || top > r1) continue;
    const l = G.strips[b.level] + 2, lw = G.strips[b.level + 1] - G.strips[b.level] - 4;
    const t0 = slotS(top, st) + 2, t1 = slotS(bot + 1, st) - 2;
    ops.push({ t: 'rect', ...R(t0, l, t1 - t0, lw), f: C.band[b.level], s: C.sep, r: 3, L: 1 });
    ops.push(labelOp(b.title, t0, t1, l, lw, b.level === 2 ? C.text : C.muted, full));
  }
  for (const o of leftOps) ops.push(o);
  if (mapsOn) {
    const l0 = laneS(3, sl), l1 = l0 + laneSize(3);
    ops.push({ t: 'rect', ...R(ta, l0, tb - ta, l1 - l0), f: C.bandBg, L: 1 });
    ops.push({ t: 'path', d: `M${P(ta, l0 + 0.5)}L${P(tb, l0 + 0.5)}M${P(ta, l1 - 0.5)}L${P(tb, l1 - 0.5)}`, s: C.sep, w: 1, L: 1 });
    mapOps(ops, st, l0, l1, r0, r1, full);
  } else {
    drawnEdges = [];
  }
  // 3: レーン名の帯（時間の方向の先頭に固定。Vertical は上、Horizontal は左）
  ops.push({ t: 'rect', ...R(0, 0, HEAD, Math.max(lMax, FIXL)), f: C.head, L: 3 });
  for (const c of laneOrder) if (c >= NFIX && vis(c)) headLane(ops, c, sl);
  ops.push({ t: 'rect', ...R(0, 0, HEAD, FIXL), f: C.head, L: 3 });
  for (const c of [0, 1, 2, 3]) headLane(ops, c, sl);
  ops.push({ t: 'path', d: `M${P(HEAD - 0.5, 0)}L${P(HEAD - 0.5, lMax)}M${P(0, FIXL - 0.5)}L${P(HEAD, FIXL - 0.5)}`, s: C.sep, w: 1, L: 3 });
  return ops;
}

// Act・Chapter・Scene の名前（時間の方向に貼り付く）
function labelOp(s, t0, t1, l, lw, f, full) {
  if (horiz) {
    const str = fit(s, Math.min(t1 - t0 - 8, 320));
    const tw = mctx.measureText(str).width;
    const x = full ? t0 + 4 : Math.max(t0 + 4, Math.min(Math.max(t0, G.HEAD) + 4, t1 - 4 - tw));
    return { t: 'text', x, y: l + lw / 2, s: str, f, L: 1 };
  }
  const y = full ? t0 + 11 : Math.min(Math.max(t0, G.HEAD) + 11, t1 - 9);
  return { t: 'text', x: l + 4, y, s: fit(s, lw - 8), f, L: 1 };
}

function headLane(ops, c, sl) {
  const s = laneS(c, sl), z = laneSize(c), col = vm.columns[c], HEAD = G.HEAD;
  if (c === selectedCol) ops.push({ t: 'rect', ...R(2, s + 1, HEAD - 4, z - 2), f: C.ghost, r: 4, L: 3 });
  if (horiz) {
    if (c === 0) {
      for (let k = 0; k < 3; k++) ops.push({ t: 'text', x: 10, y: (G.strips[k] + G.strips[k + 1]) / 2, s: t('strip.' + k), f: C.muted, L: 3 });
      return;
    }
    const y = s + z / 2;
    if (col.kind === 'character') {
      ops.push({ t: 'circle', x: 14, y, r: 5, f: col.color, L: 3 });
      ops.push({ t: 'text', x: 26, y, s: fit(col.title, HEAD - 32), f: C.text, b: 1, L: 3 });
    } else {
      ops.push({ t: 'text', x: 10, y, s: fit(t(col.title), HEAD - 16), f: C.text, b: 1, L: 3 });
    }
    return;
  }
  if (col.kind === 'character') {
    ops.push({ t: 'circle', x: s + 12, y: HEAD / 2, r: 5, f: col.color, L: 3 });
    ops.push({ t: 'text', x: s + 22, y: HEAD / 2, s: fit(col.title, z - 28), f: C.text, b: 1, L: 3 });
  } else {
    ops.push({ t: 'text', x: s + 8, y: HEAD / 2, s: fit(t(col.title), z - 12), f: C.text, b: 1, L: 3 });
  }
}

// 写像の帯の中身（モードごと。固定のレイヤー 1）。線は色ごとに1本の path にまとめる（要素の数を抑える）
function mapOps(ops, st, l0, l1, r0, r1, full) {
  drawnEdges = [];
  if (mapMode === 'selection') return;
  const all = mapMode === 'all';
  const m = (l0 + l1) / 2;
  const paths = { b: '', g: '' }, ports = { b: '', g: '' };
  const ticks = new Map(); // audience のスロット → [数, ブルーを含む]
  for (let ei = 0; ei < vm.map_edges.length; ei++) {
    const e = vm.map_edges[ei];
    if (!edgeAlive(e)) continue;
    const [ra, rb] = edgeRows(e);
    if (Math.max(ra, rb) < r0 || Math.min(ra, rb) > r1) continue;
    if (!all && e.kind === 'same' && slotOf[ra] === rb) {
      if (rb < r0 || rb > r1) continue;
      const k = ticks.get(rb);
      if (k) { k[0]++; k[1] = k[1] || e.blue; } else ticks.set(rb, [1, e.blue]);
      continue;
    }
    const inA = ra >= r0 && ra <= r1, inB = rb >= r0 && rb <= r1;
    const g = (inA && inB) || all || full ? 'full' : inB ? 'b' : inA ? 'a' : null;
    if (!g) continue; // 両端とも画面の外（通り抜けるだけの線は描かない）
    drawnEdges.push({ ei, g });
    const [tB, tA] = edgeEnds(ei, st);
    const key = e.blue ? 'b' : 'g';
    paths[key] += edgePath(g, tB, tA, l0, l1, runLine(ei, l0, l1));
    if (g !== 'a') ports[key] += portPath(tB, l0, 1);
    if (g !== 'b') ports[key] += portPath(tA, l1, -1);
  }
  const o = all ? 0.3 : 0.7;
  for (const k of ['g', 'b']) {
    const s = k === 'b' ? C.blue : C.gray;
    if (paths[k]) ops.push({ t: 'path', d: paths[k], s, w: 1, dash: '3 3', o, L: 1 });
    if (ports[k]) ops.push({ t: 'path', d: ports[k], s, w: 2, o: Math.min(1, o + 0.2), L: 1 });
  }
  // 同じ時間位置の same: 帯の中央の短い印と、2本以上なら数
  const td = { b: '', g: '' };
  for (const [rb, [n, blue]] of ticks) {
    const tc = slotS(rb, st) + G.TS / 2;
    td[blue ? 'b' : 'g'] += `M${P(tc, m - 4)}L${P(tc, m + 4)}`;
    if (n > 1) ops.push({ t: 'text', ...(horiz ? { x: tc + 5, y: m } : { x: m + 7, y: tc }), s: String(n), f: C.muted, L: 1 });
  }
  for (const k of ['g', 'b']) if (td[k]) ops.push({ t: 'path', d: td[k], s: k === 'b' ? C.blue : C.gray, w: 1.5, o: 0.6, L: 1 });
}

// 4: 重ね描き（ホバー・選択・ドラッグ）。画面の座標。body は本体の範囲、main はレーン名の帯の外に切り抜く
function overlayOps(st, sl, VT, VL) {
  const body = [], main = [], free = [];
  const TS = G.TS;
  const put = (ni, o) => (vm.nodes[ni].col < NFIX ? main : body).push(o);
  if (hoverSlot >= 0 && hoverSlot < rowAt.length && !drag) main.push({ t: 'rect', ...R(slotS(hoverSlot, st), 0, TS, VL), f: C.cross, L: 4 });
  if (!deadCol.has(3)) {
    const l0 = laneS(3, sl), l1 = l0 + laneSize(3);
    const act = activeEdges();
    for (const ei of act) {
      const e = vm.map_edges[ei];
      const [tB, tA, ra, rb] = edgeEnds(ei, st);
      const s = e.blue ? C.blue : C.gray;
      const strong = ei === hoverEdge || ei === selectedEdge;
      main.push({ t: 'path', d: edgePath('full', tB, tA, l0, l1, runLine(ei, l0, l1)) + portPath(tB, l0, 1) + portPath(tA, l1, -1), s, w: strong ? 2.5 : 2, dash: '5 3', L: 4 });
      // 誘導線: Stage 側の辺 → 写像先の項目、写像元の項目 → Audience 側の辺
      const na = vm.nodes[e.a], nb = vm.nodes[e.b];
      const tcA = slotS(ra, st) + TS / 2, tcB = slotS(rb, st) + TS / 2;
      body.push({ t: 'path', d: `M${P(tA, l1)}L${P(tcA, laneS(na.col, sl) + 3)}`, s, w: 1.2, dash: '2 3', L: 4 });
      const lbEnd = laneS(nb.col, sl) + laneSize(nb.col) - 3;
      main.push({ t: 'path', d: `M${P(tcB, lbEnd)}L${P(tB, l0)}`, s, w: 1.2, dash: '2 3', L: 4 });
      if (act.length <= 80) {
        for (const ni of [e.a, e.b]) {
          const r = nodeRect(ni, st, sl);
          put(ni, { t: 'rect', x: r.x - 1.5, y: r.y - 1.5, w: r.w + 3, h: r.h + 3, s, sw: strong ? 2 : 1.5, r: 5, L: 4 });
        }
      }
    }
  }
  if (selected >= 0 && alive(selected)) {
    const r = nodeRect(selected, st, sl);
    put(selected, { t: 'rect', x: r.x - 1.5, y: r.y - 1.5, w: r.w + 3, h: r.h + 3, s: C.sel, sw: 2, r: 5, L: 4 });
  }
  if (drag && drag.kind === 'row') {
    free.push({ t: 'rect', ...R(drag.t - TS / 2, 0, TS, VL), f: C.ghost, s: C.sel, L: 4 });
    const tt = slotS(drag.to, st);
    free.push({ t: 'path', d: `M${P(tt, 0)}L${P(tt, VL)}`, s: C.sel, w: 3, L: 4 });
  }
  if (drag && drag.kind === 'col') {
    free.push({ t: 'rect', ...R(0, drag.l - G.CHAR / 2, VT, G.CHAR), f: C.ghost, s: C.sel, L: 4 });
    const c = laneOrder[drag.to];
    const ll = c === undefined ? totalL - sl : laneS(c, sl);
    free.push({ t: 'path', d: `M${P(0, ll)}L${P(VT, ll)}`, s: C.sel, w: 3, L: 4 });
  }
  return { body, main, free };
}
function clipRects(VT, VL) {
  return { body: R(G.HEAD, FIXL, Math.max(0, VT - G.HEAD), Math.max(0, VL - FIXL)), main: R(G.HEAD, 0, Math.max(0, VT - G.HEAD), VL) };
}

// ---- 描く所: Canvas ----
function makeCanvasBackend() {
  const cv = document.createElement('canvas');
  layer.appendChild(cv);
  const ctx = cv.getContext('2d');
  let dpr = 1;
  function draw(list) {
    for (const o of list) {
      switch (o.t) {
        case 'rect': case 'node':
          ctx.beginPath();
          if (o.r || o.t === 'node') ctx.roundRect(o.x, o.y, o.w, o.h, o.r || 4); else ctx.rect(o.x, o.y, o.w, o.h);
          if (o.f) { ctx.fillStyle = o.f; ctx.fill(); }
          if (o.s) { ctx.strokeStyle = o.s; ctx.lineWidth = o.sw || 1; ctx.setLineDash([]); ctx.stroke(); }
          if (o.t === 'node') drawNodeText(o);
          break;
        case 'path':
          ctx.globalAlpha = o.o ?? 1;
          ctx.strokeStyle = o.s; ctx.lineWidth = o.w; ctx.setLineDash(o.dash ? o.dash.split(' ').map(Number) : []);
          ctx.stroke(new Path2D(o.d));
          ctx.globalAlpha = 1;
          break;
        case 'text':
          ctx.fillStyle = o.f; ctx.font = o.b ? '600 ' + FONT : FONT; ctx.fillText(o.s, o.x, o.y);
          break;
        case 'circle':
          ctx.beginPath(); ctx.arc(o.x, o.y, o.r, 0, Math.PI * 2); ctx.fillStyle = o.f; ctx.fill();
          break;
      }
    }
  }
  function drawNodeText(o) {
    let bw = 0;
    if (o.badge) {
      ctx.font = FONT; bw = Math.min(o.w / 2, mctx.measureText(o.badge).width + 10);
      ctx.beginPath(); ctx.roundRect(o.x + o.w - bw - 2, o.y + 3, bw, o.h - 6, 6); ctx.fillStyle = C.purple; ctx.fill();
      ctx.fillStyle = '#fff'; ctx.fillText(fit(o.badge, bw - 8), o.x + o.w - bw + 3, o.y + o.h / 2);
    }
    ctx.font = FONT; ctx.fillStyle = C.text; ctx.fillText(fit(o.text, o.w - 10 - bw), o.x + 5, o.y + o.h / 2);
  }
  function clipDraw(list, r) {
    if (!list.length) return;
    ctx.save(); ctx.beginPath(); ctx.rect(r.x, r.y, r.w, r.h); ctx.clip(); draw(list); ctx.restore();
  }
  return {
    paint(st, sl, VT, VL, r0, r1, W, H) {
      dpr = window.devicePixelRatio || 1;
      if (cv.width !== Math.round(W * dpr) || cv.height !== Math.round(H * dpr)) {
        cv.width = Math.round(W * dpr); cv.height = Math.round(H * dpr);
        cv.style.width = W + 'px'; cv.style.height = H + 'px';
      }
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.textBaseline = 'middle';
      ctx.clearRect(0, 0, W, H);
      const ops = buildOps(st, sl, VT, VL, r0, r1, false);
      draw(ops);
      const ov = overlayOps(st, sl, VT, VL), cr = clipRects(VT, VL);
      clipDraw(ov.body, cr.body); clipDraw(ov.main, cr.main); draw(ov.free);
      return ops.length;
    },
  };
}

// ---- 描く所: SVG（要素の使い回し） ----
const NS = 'http://www.w3.org/2000/svg';
function setA(el, k, v) { if (el.getAttribute(k) !== String(v)) el.setAttribute(k, v); }
function applySvg(g, list) {
  // ノードは <g><rect/><rect badge/><text/><text badge/></g> にまとめる
  const kids = g.children;
  let i = 0;
  for (const o of list) {
    const tag = o.t === 'node' ? 'g' : o.t;
    let el = kids[i];
    if (!el || el.localName !== tag || (tag === 'g') !== (el.dataset.node === '1')) {
      const nel = document.createElementNS(NS, tag);
      if (tag === 'g') {
        nel.dataset.node = '1';
        for (const k of ['rect', 'rect', 'text', 'text']) nel.appendChild(document.createElementNS(NS, k));
      }
      if (el) g.replaceChild(nel, el); else g.appendChild(nel);
      el = nel;
    }
    switch (o.t) {
      case 'rect':
        setA(el, 'x', o.x); setA(el, 'y', o.y); setA(el, 'width', Math.max(0, o.w)); setA(el, 'height', Math.max(0, o.h));
        setA(el, 'rx', o.r || 0); setA(el, 'fill', o.f || 'none'); setA(el, 'stroke', o.s || 'none'); setA(el, 'stroke-width', o.sw || 1);
        break;
      case 'path':
        setA(el, 'd', o.d); setA(el, 'fill', 'none'); setA(el, 'stroke', o.s); setA(el, 'stroke-width', o.w);
        setA(el, 'stroke-opacity', o.o ?? 1);
        if (o.dash) setA(el, 'stroke-dasharray', o.dash); else if (el.hasAttribute('stroke-dasharray')) el.removeAttribute('stroke-dasharray');
        break;
      case 'text':
        setA(el, 'x', o.x); setA(el, 'y', o.y); setA(el, 'fill', o.f); setA(el, 'font-weight', o.b ? 600 : 400);
        if (el.textContent !== o.s) el.textContent = o.s;
        break;
      case 'circle':
        setA(el, 'cx', o.x); setA(el, 'cy', o.y); setA(el, 'r', o.r); setA(el, 'fill', o.f);
        break;
      case 'node': {
        const [r, br, tx, bt] = el.children;
        setA(r, 'x', o.x); setA(r, 'y', o.y); setA(r, 'width', o.w); setA(r, 'height', o.h); setA(r, 'rx', 4);
        setA(r, 'fill', o.f); setA(r, 'stroke', o.s);
        let bw = 0;
        if (o.badge) {
          bw = Math.min(o.w / 2, mctx.measureText(o.badge).width + 10);
          setA(br, 'x', o.x + o.w - bw - 2); setA(br, 'y', o.y + 3); setA(br, 'width', bw); setA(br, 'height', o.h - 6);
          setA(br, 'rx', 6); setA(br, 'fill', C.purple); setA(br, 'visibility', 'visible');
          setA(bt, 'x', o.x + o.w - bw + 3); setA(bt, 'y', o.y + o.h / 2); setA(bt, 'fill', '#fff'); setA(bt, 'visibility', 'visible');
          const s = fit(o.badge, bw - 8); if (bt.textContent !== s) bt.textContent = s;
        } else {
          setA(br, 'visibility', 'hidden'); setA(bt, 'visibility', 'hidden');
        }
        setA(tx, 'x', o.x + 5); setA(tx, 'y', o.y + o.h / 2); setA(tx, 'fill', C.text);
        const s = fit(o.text, o.w - 10 - bw); if (tx.textContent !== s) tx.textContent = s;
        break;
      }
    }
    i++;
  }
  while (kids.length > i) g.removeChild(g.lastChild);
}
// 重ね描きの3つのグループ（切り抜きの矩形つき）
function makeOverlay(svg) {
  const defs = document.createElementNS(NS, 'defs');
  const clip = {};
  for (const k of ['body', 'main']) {
    const cp = document.createElementNS(NS, 'clipPath');
    cp.id = 'ts-clip-' + k;
    const r = document.createElementNS(NS, 'rect');
    cp.appendChild(r); defs.appendChild(cp); clip[k] = r;
  }
  const gb = document.createElementNS(NS, 'g'), gm = document.createElementNS(NS, 'g'), gf = document.createElementNS(NS, 'g');
  gb.setAttribute('clip-path', 'url(#ts-clip-body)'); gm.setAttribute('clip-path', 'url(#ts-clip-main)');
  svg.append(defs, gb, gm, gf);
  return (st, sl, VT, VL) => {
    const cr = clipRects(VT, VL);
    for (const k of ['body', 'main']) {
      const r = cr[k], el = clip[k];
      setA(el, 'x', r.x); setA(el, 'y', r.y); setA(el, 'width', r.w); setA(el, 'height', r.h);
    }
    const ov = overlayOps(st, sl, VT, VL);
    applySvg(gb, ov.body); applySvg(gm, ov.main); applySvg(gf, ov.free);
  };
}
function makeSvgBackend() {
  const svg = document.createElementNS(NS, 'svg');
  const g = document.createElementNS(NS, 'g');
  svg.append(g);
  const overlay = makeOverlay(svg);
  layer.appendChild(svg);
  return {
    paint(st, sl, VT, VL, r0, r1, W, H) {
      setA(svg, 'width', W); setA(svg, 'height', H);
      const ops = buildOps(st, sl, VT, VL, r0, r1, false);
      applySvg(g, ops); overlay(st, sl, VT, VL);
      return ops.length;
    },
  };
}
function makeSvgFullBackend() {
  const svg = document.createElementNS(NS, 'svg');
  const gs = [0, 1, 2, 3].map(() => document.createElementNS(NS, 'g'));
  svg.append(...gs);
  const overlay = makeOverlay(svg);
  layer.appendChild(svg);
  let built = null, count = 0, dirty = true;
  return {
    invalidate() { dirty = true; },
    paint(st, sl, VT, VL, r0, r1, W, H) {
      setA(svg, 'width', W); setA(svg, 'height', H);
      const key = `${horiz},${sl},${VL}`;
      if (dirty || built !== key) {
        // 全部のスロットを、時間の方向のずれ 0 の座標で作る（レーンの方向のスクロール・確定の操作のときだけ作り直す）
        const ops = buildOps(0, sl, VT, VL, 0, rowAt.length - 1, true);
        for (let L = 0; L < 4; L++) applySvg(gs[L], ops.filter((o) => o.L === L));
        built = key; dirty = false; count = ops.length;
      }
      const tr = horiz ? `translate(${-st} 0)` : `translate(0 ${-st})`;
      for (const L of [0, 1, 2]) setA(gs[L], 'transform', tr);
      overlay(st, sl, VT, VL);
      return count;
    },
  };
}

// ---- 1フレーム分を描く ----
let backend = null;
let lastOps = 0;
function frame(force) {
  if (!backend || !vm) return 0;
  const W = vp.clientWidth, H = vp.clientHeight;
  const st = getT(), sl = getL(), VT = horiz ? W : H, VL = horiz ? H : W;
  const key = `${horiz},${st},${sl},${W},${H}`;
  if (!force && key === lastDrawn) return 0;
  lastDrawn = key;
  layer.style.width = W + 'px'; layer.style.height = H + 'px';
  const r0 = Math.max(0, Math.floor(st / G.TS));
  const r1 = Math.min(rowAt.length - 1, Math.floor((st + VT - G.HEAD) / G.TS) + 1);
  lastOps = backend.paint(st, sl, VT, VL, r0, r1, W, H);
  return lastOps;
}
function invalidate() { if (backend && backend.invalidate) backend.invalidate(); frame(true); }
let rafPending = false;
function requestFrame() {
  if (rafPending) return;
  rafPending = true;
  requestAnimationFrame(() => { rafPending = false; frame(true); });
}
vp.addEventListener('scroll', () => frame(false), { passive: true });
window.addEventListener('resize', () => frame(true));

// ---- 当たり判定 ----
function distSeg(px, py, a, b) {
  const dx = b[0] - a[0], dy = b[1] - a[1];
  const L2 = dx * dx + dy * dy;
  let u = L2 ? ((px - a[0]) * dx + (py - a[1]) * dy) / L2 : 0;
  u = Math.max(0, Math.min(1, u));
  const x = a[0] + u * dx - px, y = a[1] + u * dy - py;
  return x * x + y * y;
}
function hitEdge(tt, l) {
  const st = getT(), sl = getL(), l0 = laneS(3, sl), l1 = l0 + laneSize(3);
  let best = -1, bd = 6 * 6;
  const cand = drawnEdges.concat(activeEdges().map((ei) => ({ ei, g: 'full' })));
  for (const { ei, g } of cand) {
    const [tB, tA] = edgeEnds(ei, st);
    if (g === 'full' && (tt < Math.min(tA, tB) - 8 || tt > Math.max(tA, tB) + 8)) continue;
    const pts = edgeSamples(g, tB, tA, l0, l1, runLine(ei, l0, l1));
    for (let k = 1; k < pts.length; k++) {
      const d = distSeg(tt, l, pts[k - 1], pts[k]);
      if (d < bd) { bd = d; best = ei; }
    }
  }
  return best;
}
function hit(clientX, clientY) {
  const r = layer.getBoundingClientRect();
  const x = clientX - r.left, y = clientY - r.top;
  const tt = horiz ? x : y, l = horiz ? y : x;
  const st = getT(), sl = getL();
  let col = -1, di = -1;
  for (let k = 0; k < laneOrder.length; k++) {
    const c = laneOrder[k];
    if (c >= NFIX && l < FIXL) continue;
    const s = laneS(c, sl);
    if (l >= s && l < s + laneSize(c)) { col = c; di = k; break; }
  }
  if (tt < G.HEAD) return { area: 'head', col, di, t: tt, l, edge: -1 };
  const dr = Math.floor((tt - G.HEAD + st) / G.TS);
  if (dr < 0 || dr >= rowAt.length) return { area: 'none', t: tt, l, edge: -1 };
  const lr = rowAt[dr];
  let node = col >= 0 ? cellNode.get(lr * 4096 + col) : undefined;
  if (node !== undefined && !alive(node)) node = undefined;
  let band = null;
  if (col === 0) {
    const off = l - laneOff[0];
    const level = off < G.strips[1] ? 0 : off < G.strips[2] ? 1 : 2;
    band = vm.bands.find((b) => !b.dead && b.level === level && Math.min(rowPos[b.row_start], rowPos[b.row_end]) <= dr && Math.max(rowPos[b.row_start], rowPos[b.row_end]) >= dr) || null;
  }
  const edge = col === 3 && !deadCol.has(3) ? hitEdge(tt, l) : -1;
  return { area: 'body', col, di, dr, node, band, edge, t: tt, l };
}
function setHover(h) {
  const n = h && h.area === 'body' && h.node !== undefined ? h.node : -1;
  const e = h && h.edge >= 0 ? h.edge : -1;
  const s = h && h.area === 'body' ? h.dr : -1;
  if (n === hoverNode && e === hoverEdge && s === hoverSlot) return;
  hoverNode = n; hoverEdge = e; hoverSlot = s;
  layer.style.cursor = e >= 0 || n >= 0 ? 'pointer' : '';
  requestFrame();
}

// ---- ドラッグ（時間のスロット・人物のレーン）。仮の位置を重ね描きし、離した時点で確定する ----
function dragBegin(kind, h) {
  if (kind === 'row') drag = { kind, from: h.dr, to: h.dr, t: h.t };
  else drag = { kind, from: h.di, to: h.di, l: h.l };
  frame(true);
}
function dragMove(tt, l) {
  if (!drag) return;
  if (drag.kind === 'row') {
    drag.t = tt;
    drag.to = Math.max(0, Math.min(rowAt.length, Math.round((tt - G.HEAD + getT()) / G.TS)));
  } else {
    drag.l = l;
    let to = laneOrder.length;
    for (let k = 5; k < laneOrder.length; k++) {
      const c = laneOrder[k];
      if (l < laneS(c, getL()) + laneSize(c) / 2) { to = k; break; }
    }
    drag.to = Math.max(5, to);
  }
  frame(true);
}
function dragEnd(commit) {
  if (!drag) return;
  const d = drag; drag = null;
  if (commit && d.kind === 'row' && d.to !== d.from && d.to !== d.from + 1) {
    const [lr] = rowAt.splice(d.from, 1);
    rowAt.splice(d.to > d.from ? d.to - 1 : d.to, 0, lr);
    recalcRows();
  }
  if (commit && d.kind === 'col' && d.to !== d.from && d.to !== d.from + 1) {
    const [c] = laneOrder.splice(d.from, 1);
    laneOrder.splice(d.to > d.from ? d.to - 1 : d.to, 0, c);
    recalcLanes();
  }
  invalidate();
}
function layerTL(e) {
  const r = layer.getBoundingClientRect();
  const x = e.clientX - r.left, y = e.clientY - r.top;
  return horiz ? [x, y] : [y, x];
}

layer.addEventListener('pointerdown', (e) => {
  if (e.button !== 0) return;
  const h = hit(e.clientX, e.clientY);
  pending = { h, x0: e.clientX, y0: e.clientY };
  layer.setPointerCapture(e.pointerId);
});
layer.addEventListener('pointermove', (e) => {
  lastPointer = { x: e.clientX, y: e.clientY };
  if (pending && !drag) {
    const dx = e.clientX - pending.x0, dy = e.clientY - pending.y0;
    const dt = horiz ? dx : dy, dl = horiz ? dy : dx;
    const h = pending.h;
    if (Math.abs(dt) > 4 && h.area === 'body' && (h.col === 1 || h.col === 2)) dragBegin('row', h);
    else if (Math.abs(dl) > 4 && h.area === 'head' && h.col >= 5) dragBegin('col', h);
  }
  if (drag) { const [tt, l] = layerTL(e); dragMove(tt, l); return; }
  if (!pending) setHover(hit(e.clientX, e.clientY));
});
layer.addEventListener('pointerleave', () => { if (!drag && !pending) setHover(null); });
layer.addEventListener('pointerup', (e) => {
  lastPointer = { x: e.clientX, y: e.clientY };
  if (drag) { dragEnd(true); pending = null; return; }
  const p = pending; pending = null;
  if (!p) return;
  const h = p.h;
  if (h.area === 'head' && h.col >= 0) { selectedCol = h.col; selected = -1; selectedEdge = -1; frame(true); return; }
  if (h.area === 'body' && h.edge >= 0) { selectedEdge = h.edge; selected = -1; openPopup({ edge: h.edge }); return; }
  if (h.area === 'body' && h.node !== undefined) { selected = h.node; selectedEdge = -1; selectedCol = h.col; openPopup({ node: h.node }); return; }
  if (h.area === 'body' && h.band) { openPopup({ band: h.band }); return; }
  selected = -1; selectedEdge = -1; frame(true);
});
window.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && drag) { dragEnd(false); return; }
  if ((e.metaKey || e.ctrlKey) && e.shiftKey && !e.altKey && e.code === 'KeyL' && !e.isComposing) {
    e.preventDefault();
    setLayout(!horiz);
  }
});

// ---- ポップアップ（タイトルだけを表に出し、詳細はここで表示・編集。R-043。写像の種類と説明もここだけ） ----
const popup = document.getElementById('popup');
const pt = document.getElementById('pt'), pb = document.getElementById('pb'), pk = document.getElementById('pk');
const pinfo = document.getElementById('pinfo');
let editing = null;
function openPopup(target) {
  editing = target;
  const isEdge = target.edge !== undefined;
  popup.classList.toggle('edge', isEdge);
  let x = lastPointer.x + 8, y = lastPointer.y + 12, rh = 30;
  if (isEdge) {
    const e = vm.map_edges[target.edge];
    pk.value = MAP_KINDS.includes(e.kind) ? e.kind : 'same';
    pb.value = e.note;
    pinfo.textContent = `${t('audience')}: ${vm.nodes[e.b].title}\n${t('stage')}: ${vm.nodes[e.a].title}`;
  } else {
    const item = target.node !== undefined ? vm.nodes[target.node] : target.band;
    pt.value = item.title; pb.value = item.body;
    if (target.node !== undefined) {
      const r = nodeRect(target.node, getT(), getL());
      const lr = layer.getBoundingClientRect();
      x = lr.left + r.x; y = lr.top + r.y + r.h + 4; rh = r.h;
    }
  }
  popup.hidden = false;
  const pw = popup.offsetWidth, ph = popup.offsetHeight;
  if (x + pw > window.innerWidth - 8) x = window.innerWidth - pw - 8;
  if (y + ph > window.innerHeight - 8) y = Math.max(8, y - ph - rh - 8);
  popup.style.left = Math.max(8, x) + 'px'; popup.style.top = y + 'px';
  (isEdge ? pk : pt).focus();
  frame(true);
}
function closePopup() { popup.hidden = true; editing = null; }
async function savePopup() {
  if (!editing) return null;
  const target = editing;
  if (target.edge !== undefined) {
    const e = vm.map_edges[target.edge];
    const res = await invoke('update_item', { id: e.id, title: pk.value, body: pb.value });
    e.kind = res.title; e.note = res.body;
    closePopup(); invalidate();
    return res;
  }
  const item = target.node !== undefined ? vm.nodes[target.node] : target.band;
  const res = await invoke('update_item', { id: item.id, title: pt.value, body: pb.value });
  item.title = res.title; item.body = res.body;
  closePopup(); invalidate();
  return res;
}
for (const el of [pt, pk]) {
  el.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !e.isComposing && e.keyCode !== 229) { e.preventDefault(); savePopup(); }
    if (e.key === 'Escape' && !e.isComposing) closePopup();
  });
}
pb.addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && (e.metaKey || e.ctrlKey) && !e.isComposing) { e.preventDefault(); savePopup(); }
  if (e.key === 'Escape' && !e.isComposing) closePopup();
});
document.getElementById('psave').addEventListener('click', savePopup);
document.getElementById('pcancel').addEventListener('click', closePopup);

// ---- 行（時間のスロット）・列（人物のレーン）の追加と削除 ----
function topRow() { return Math.max(0, Math.floor(getT() / G.TS)); }
function addRow() {
  const at = selected >= 0 && alive(selected) ? rowPos[vm.nodes[selected].row] + 1 : topRow();
  const lr = rowNodes.length;
  rowNodes.push([]); rowInter.push([]);
  const id = 'new-' + lr;
  vm.nodes.push({ id, row: lr, col: 1, kind: 'shot', title: t('newShot'), body: '', badge: '' });
  const ni = vm.nodes.length - 1;
  rowNodes[lr].push(ni); cellNode.set(lr * 4096 + 1, ni);
  rowAt.splice(at, 0, lr);
  recalcRows(); resizeSpacer(); selected = ni; invalidate();
  return ni;
}
function deleteRow() {
  const dr = selected >= 0 && alive(selected) ? rowPos[vm.nodes[selected].row] : -1;
  if (dr < 0) return false;
  rowAt.splice(dr, 1);
  recalcRows(); resizeSpacer(); selected = -1; invalidate();
  return true;
}
function addColumn() {
  const i = vm.columns.length;
  vm.columns.push({ key: 'new-c' + i, title: t('newCharacter'), kind: 'character', color: '#5e5ce6' });
  laneOrder.push(i); recalcLanes(); resizeSpacer(); selectedCol = i; invalidate();
  return i;
}
function deleteColumn() {
  if (selectedCol < 5) return false;
  laneOrder = laneOrder.filter((c) => c !== selectedCol); deadCol.add(selectedCol);
  recalcLanes(); resizeSpacer(); selectedCol = -1; invalidate();
  return true;
}
document.getElementById('btn-add-row').addEventListener('click', addRow);
document.getElementById('btn-del-row').addEventListener('click', deleteRow);
document.getElementById('btn-add-col').addEventListener('click', addColumn);
document.getElementById('btn-del-col').addEventListener('click', deleteColumn);

// ---- 表示の切り替え（Layout・Mappings・Sample）。状態は URL の問い合わせ部に写す（描き方の切り替えで消えないように） ----
function syncControls() {
  for (const b of document.querySelectorAll('#seg-layout button')) b.classList.toggle('on', (b.dataset.v === 'horizontal') === horiz);
  for (const b of document.querySelectorAll('#seg-maps button')) b.classList.toggle('on', b.dataset.v === mapMode);
  document.getElementById('sample').value = sampleName;
}
function stateQuery(extra) {
  const q = new URLSearchParams(location.search);
  q.set('layout', horiz ? 'horizontal' : 'vertical'); q.set('maps', mapMode); q.set('sample', sampleName);
  for (const [k, v] of Object.entries(extra || {})) q.set(k, v);
  return '?' + q.toString();
}
function saveState() { try { history.replaceState(null, '', stateQuery()); } catch (_) { /* 使えない環境では残さない */ } syncControls(); }
function firstVisibleLane() {
  const sl = getL();
  for (const c of laneOrder) if (c >= NFIX && laneS(c, sl) + laneSize(c) > FIXL) return c;
  return NFIX;
}
// 向きを切り替える。選択中の項目（無ければ画面の中央の時間位置）と、見えていた人物のレーンを画面の中に保つ
function setLayout(h) {
  if (h === horiz) return;
  const hasSel = vm && selected >= 0 && alive(selected);
  let dr = 0, lane = 3;
  if (vm) {
    dr = hasSel ? rowPos[vm.nodes[selected].row]
      : Math.max(0, Math.min(rowAt.length - 1, Math.floor((getT() + (viewT() - G.HEAD) / 2) / G.TS)));
    lane = hasSel ? vm.nodes[selected].col : firstVisibleLane();
  }
  horiz = h; G = horiz ? GEOM.horizontal : GEOM.vertical;
  if (vm) {
    recalcLanes(); recalcPorts(); resizeSpacer();
    setT(Math.max(0, dr * G.TS + G.TS / 2 - (viewT() - G.HEAD) / 2));
    const VL = viewL();
    if (lane < NFIX) setL(0);
    else if (hasSel) setL(Math.max(0, laneOff[lane] - FIXL - (VL - FIXL) / 2 + laneSize(lane) / 2));
    else setL(Math.max(0, laneOff[lane] - FIXL));
    lastDrawn = '';
    invalidate();
  }
  saveState();
}
function setMapMode(m) { mapMode = m; saveState(); invalidate(); }
async function setSample(name) {
  if (name === sampleName && vm) return;
  sampleName = name;
  saveState();
  try { await loadSample(); } catch (e) { statusEl.textContent = `${t('error')}: ${String(e && e.message || e)}`; }
}
function makeBackend() {
  return cfg.render === 'canvas' ? makeCanvasBackend() : cfg.render === 'svgfull' ? makeSvgFullBackend() : makeSvgBackend();
}
async function loadSample() {
  statusEl.textContent = t('loading');
  closePopup();
  const t0 = performance.now();
  const buf = await invoke('load_view', { sample: sampleName });
  const t1 = performance.now();
  vm = JSON.parse(typeof buf === 'string' ? buf : new TextDecoder().decode(buf));
  const t2 = performance.now();
  indexModel();
  if (!backend) backend = makeBackend();
  vp.scrollTop = 0; vp.scrollLeft = 0; lastDrawn = '';
  invalidate();
  const t3 = performance.now();
  statusEl.textContent = `${t('ready')} — ${rowAt.length} ${t('rows')} · ${vm.map_edges.length} ${t('mappingsN')} · ${cfg.render}`;
  log(`load mode=${cfg.render} layout=${horiz ? 'horizontal' : 'vertical'} sample=${sampleName} ipc_ms=${(t1 - t0).toFixed(1)} parse_ms=${(t2 - t1).toFixed(1)} first_render_ms=${(t3 - t2).toFixed(1)} rows=${vm.rows} nodes=${vm.nodes.length} map_edges=${vm.map_edges.length} dom_nodes=${document.getElementsByTagName('*').length}`);
}

// ---- 計測 ----
function summarize(xs) {
  if (!xs.length) return 'frames=0';
  const s = [...xs].sort((a, b) => a - b);
  const avg = xs.reduce((a, b) => a + b, 0) / xs.length;
  const p99 = s[Math.min(s.length - 1, Math.ceil(s.length * 0.99) - 1)];
  const over = xs.filter((v) => v > 1000 / 60 + 0.5).length * 100 / xs.length;
  const over25 = xs.filter((v) => v > 25).length * 100 / xs.length;
  return `frames=${xs.length} avg_ms=${avg.toFixed(2)} p99_ms=${p99.toFixed(2)} max_ms=${s[s.length - 1].toFixed(2)} over_16_7_pct=${over.toFixed(1)} over_25_pct=${over25.toFixed(1)}`;
}
const raf = () => new Promise((r) => requestAnimationFrame(r));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
function tri(travel, max) { if (max <= 0) return 0; const p = max * 2, v = travel % p; return v > max ? p - v : v; }

// 経過時間で位置を決めて rAF ごとに動かし、フレームの間隔と JS の仕事（位置の変更＋描く命令＋DOM／Canvas）を記録する
async function runFrames(label, secs, step) {
  const iv = [], work = [];
  let last = null;
  const t0 = performance.now();
  for (;;) {
    const now = await raf();
    if (last !== null) iv.push(now - last);
    last = now;
    const el = (performance.now() - t0) / 1000;
    if (el >= secs) break;
    const w0 = performance.now();
    step(el);
    work.push(performance.now() - w0);
  }
  log(`frames mode=${cfg.render} what=${label} ${summarize(iv)} visibility=${document.visibilityState}`);
  log(`work mode=${cfg.render} what=${label} ${summarize(work)} ops_last=${lastOps}`);
}

async function autoScroll() {
  const maxY = vp.scrollHeight - vp.clientHeight, maxX = vp.scrollWidth - vp.clientWidth;
  await runFrames('scroll_v', 8, (el) => { vp.scrollTop = tri(el * 1500, maxY); frame(false); });
  vp.scrollTop = 0; frame(false);
  await runFrames('scroll_h', 3, (el) => { vp.scrollLeft = tri(el * 1000, maxX); frame(false); });
  vp.scrollLeft = 0; vp.scrollTop = 0; frame(false);
}
async function autoDrag() {
  const VT = viewT(), VL = viewL();
  const startRow = topRow() + 2, lr = rowAt[startRow];
  const t0 = G.HEAD + 2.5 * G.TS, lRow = G.lanes[0] + G.lanes[1] / 2;
  dragBegin('row', { dr: startRow, t: t0 });
  await runFrames('drag_row', 3, (el) => dragMove(t0 + Math.min(el * 200, VT - 4 * G.TS - G.HEAD), lRow));
  dragEnd(true);
  const rowMoved = rowPos[lr] !== startRow;
  const fromDi = 5, c = laneOrder[fromDi];
  dragBegin('col', { di: fromDi, l: laneS(c, getL()) + G.CHAR / 2 });
  const l0 = FIXL + (VL - FIXL) * 0.3, l1 = VL - 60;
  await runFrames('drag_col', 3, (el) => dragMove(G.HEAD / 2, l0 + Math.min(el * 150, Math.max(0, l1 - l0))));
  dragEnd(true);
  const colMoved = laneOrder.indexOf(c) !== fromDi;
  // 追加・削除
  selected = -1; const ni = addRow(); const added = rowPos[vm.nodes[ni].row] >= 0;
  selected = ni; const delOk = deleteRow();
  const ci = addColumn(); selectedCol = ci; const delColOk = deleteColumn();
  log(`drag_result layout=${horiz ? 'horizontal' : 'vertical'} row_moved=${rowMoved} col_moved=${colMoved} add_row=${added} delete_row=${delOk} add_col=${ci > 0} delete_col=${delColOk}`);
}
async function autoPopup() {
  const times = [], rts = [];
  let ok = 0, n = 0;
  const cand = [];
  for (let dr = topRow(); dr < topRow() + 25 && dr < rowAt.length; dr++) for (const i of rowNodes[rowAt[dr]]) if (alive(i)) cand.push(i);
  for (let k = 0; k < 20 && cand.length; k++) {
    const i = cand[k % cand.length];
    await raf();
    const t0 = performance.now();
    selected = i; openPopup({ node: i });
    await raf(); await raf();
    times.push(performance.now() - t0);
    const title = `テスト見出し${k}「𠮷野」🌸 ABC`, body = `一行目の詳細\n二行目（全角スペース　入り）\nemoji 👩‍👩‍👧 end`;
    pt.value = title; pb.value = body;
    const r0 = performance.now();
    const res = await savePopup();
    rts.push(performance.now() - r0);
    n++;
    if (res && res.title === title && res.body === body && vm.nodes[i].title === title) ok++;
  }
  log(`popup mode=${cfg.render} open_${summarize(times).replace('frames=', 'n=')}`);
  log(`popup_roundtrip mode=${cfg.render} ${summarize(rts).replace('frames=', 'n=')} ok=${ok}/${n}`);
}

// 画面の確認用（ブラウザーで静的に開いたときだけ）: ?select=<項目の ID> でその項目を選び、画面の中に入れる。
// ?hover=<項目の ID> はホバーの代わり（写像の強調とクロスヘアを確かめる）
function debugSelect(q) {
  if (TAURI) return;
  for (const [k, which] of [['select', 'sel'], ['hover', 'hov']]) {
    const id = q.get(k);
    if (!id) continue;
    const i = vm.nodes.findIndex((n) => n.id === id);
    if (i < 0) continue;
    if (which === 'sel') selected = i; else { hoverNode = i; hoverSlot = rowPos[vm.nodes[i].row]; }
    const dr = rowPos[vm.nodes[i].row];
    setT(Math.max(0, dr * G.TS + G.TS / 2 - (viewT() - G.HEAD) / 2));
    const c = vm.nodes[i].col;
    if (c >= NFIX) setL(Math.max(0, laneOff[c] - FIXL - (viewL() - FIXL) / 2));
  }
  const at = q.get('at');
  if (at) setT(Math.max(0, Number(at) * G.TS));
  invalidate();
}

async function main() {
  cfg = await invoke('config');
  // 窓の中の切り替え（?render=svg|canvas|svgfull、?layout=、?maps=、?sample=）。環境変数の指定より優先する
  const q = new URLSearchParams(location.search);
  if (q.get('render')) cfg.render = q.get('render');
  horiz = q.get('layout') !== 'vertical';
  G = horiz ? GEOM.horizontal : GEOM.vertical;
  if (['differences', 'selection', 'all'].includes(q.get('maps'))) mapMode = q.get('maps');
  sampleName = q.get('sample') === 'stress' ? 'stress' : 'realistic';
  const sel = document.getElementById('render-mode');
  if (['svg', 'canvas', 'svgfull'].includes(cfg.render)) sel.value = cfg.render;
  else sel.hidden = true;
  sel.addEventListener('change', () => { location.search = stateQuery({ render: sel.value }); });
  document.getElementById('title').textContent = 'terastory S0';
  document.getElementById('version').textContent = 'v' + cfg.version;
  for (const [id, k] of [['btn-add-row', 'addRow'], ['btn-del-row', 'delRow'], ['btn-add-col', 'addCol'], ['btn-del-col', 'delCol'],
    ['lbl-title', 'title'], ['lbl-body', 'details'], ['lbl-kind', 'kind'], ['psave', 'save'], ['pcancel', 'cancel'],
    ['lbl-layout', 'layout'], ['lbl-maps', 'mappings'], ['lbl-sample', 'sample']]) document.getElementById(id).textContent = t(k);
  for (const b of document.querySelectorAll('#toolbar .seg button')) b.textContent = t(b.dataset.v);
  for (const o of document.querySelectorAll('#sample option')) o.textContent = t(o.value);
  for (const k of MAP_KINDS) { const o = document.createElement('option'); o.value = k; o.textContent = t('kind.' + k); pk.appendChild(o); }
  document.getElementById('seg-layout').title = t('layoutTip');
  document.getElementById('seg-maps').title = t('mapsTip');
  for (const b of document.querySelectorAll('#seg-layout button')) b.addEventListener('click', () => setLayout(b.dataset.v === 'horizontal'));
  for (const b of document.querySelectorAll('#seg-maps button')) b.addEventListener('click', () => setMapMode(b.dataset.v));
  document.getElementById('sample').addEventListener('change', (e) => setSample(e.target.value));
  syncControls();
  if (cfg.render !== 'empty') {
    try { await loadSample(); } catch (e) { statusEl.textContent = `${t('error')}: ${String(e && e.message || e)}`; throw e; }
    debugSelect(q);
  } else {
    for (const id of ['seg-layout', 'seg-maps', 'sample', 'lbl-layout', 'lbl-maps', 'lbl-sample']) document.getElementById(id).hidden = true;
    statusEl.textContent = t('ready');
  }
  await raf(); await raf();
  const since = cfg.measure_launch_ms ? (Date.now() - cfg.measure_launch_ms).toFixed(1) : 'NA';
  log(`first_paint mode=${cfg.render} since_launch_ms=${since} since_page_ms=${(performance.now()).toFixed(1)} main_to_config_ms=${cfg.since_main_ms.toFixed(1)} visibility=${document.visibilityState} version_shown=${document.getElementById('version').textContent} dpr=${window.devicePixelRatio}`);
  if (cfg.auto && cfg.render !== 'empty') {
    await sleep(cfg.auto_delay_ms);
    log(`auto_start mode=${cfg.render}`);
    const parts = cfg.auto.split(',');
    if (parts.includes('scroll')) await autoScroll();
    if (parts.includes('drag')) await autoDrag();
    if (parts.includes('popup')) await autoPopup();
    log(`auto_done mode=${cfg.render} dom_nodes=${document.getElementsByTagName('*').length}`);
  }
  if (cfg.snapshot) {
    setT(40 * G.TS); frame(true);
    if (cfg.auto.includes('shotpopup')) { const c = rowNodes[rowAt[42]].find(alive); if (c !== undefined) { selected = c; openPopup({ node: c }); } }
    await raf(); await raf(); await sleep(300);
    await invoke('take_snapshot', { path: cfg.snapshot });
    await sleep(1500);
  }
  if (cfg.quit_after_auto) { await sleep(cfg.snapshot ? 0 : 15000); invoke('quit'); }
}
main().catch((e) => log('error ' + String(e && e.stack || e)));
