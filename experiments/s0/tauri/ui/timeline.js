'use strict';
// S0 の Tauri の試作: 縦のタイムライン（docs/steps/S0.md の 1〜4）。素の JavaScript。
//
// 描き方（TERASTORY_RENDER）:
//   svg     … 見えている行と列だけを1枚の SVG に描く（要素は使い回す。仮想化）
//   svgfull … 全部の行を SVG に描いておき、縦のスクロールは transform だけを変える（試作 v0.2 に近い作り）
//   canvas  … 見えている範囲を Canvas 2D に描く
//   empty   … 空の窓（版の表示だけ）
// 3つの描き方は同じ「描く命令の列」（ops）を作り、描く所だけを替える（比較を公平にするため）。
// 計測（TERASTORY_MEASURE / TERASTORY_AUTO）は合成の OS のイベントを使わず、この中のタイマーで行う。
// 作品のデータは textContent・属性として入れ、HTML として解釈しない（PLAN §5）。

// 画面の文言の辞書（GUI は英語。R-032。製品では ui/strings/en.json に集める）
const STR = {
  'col.divisions': 'Acts / Chapters / Scenes', 'col.shots': 'Shots', 'col.understanding': 'Understanding',
  'col.mapping': 'Mapping', 'col.world': 'World',
  addRow: 'Add Row', delRow: 'Delete Row', addCol: 'Add Character', delCol: 'Delete Character',
  title: 'Title', details: 'Details', save: 'Save', cancel: 'Cancel',
  newShot: 'New shot', newCharacter: 'New character', ready: 'Ready', rows: 'rows',
};
const t = (k) => STR[k] ?? k;
const invoke = window.__TAURI__.core.invoke;
const log = (line) => invoke('log', { line }).catch(() => {});

const ROWH = 30, HEADH = 34, CHARW = 120;
const FIXW = [200, 170, 170, 150, 130]; // Acts/Chapters/Scenes, Shots, Understanding, Mapping, World
const LEFTW = FIXW[0] + FIXW[1] + FIXW[2]; // 左に固定する Audience の3列
const STRIP = [0, 40, 80, 200]; // Acts/Chapters/Scenes の列の中の3つの帯の x
const FONT = '12px -apple-system, BlinkMacSystemFont, "Hiragino Sans", "Segoe UI", "Noto Sans CJK JP", sans-serif';
const C = {
  bg: '#ffffff', grid: '#ececf0', sep: '#d1d1d6', node: '#f2f2f7', nodeStroke: '#c7c7cc', text: '#1d1d1f',
  muted: '#6e6e73', gray: '#8e8e93', blue: '#0a84ff', purple: '#8e44ec', orange: '#ff9500', head: '#f5f5f7',
  sel: '#0a84ff', band: ['#e5e5ea', '#ededf2', '#f7f7fa'], ghost: 'rgba(10,132,255,0.15)',
};

let cfg, vm;
let colOrder = [];   // 表示の順の列（vm.columns の添字）
let colX = [];       // 列 → 内容の座標の x（左に固定する列は画面の x と同じ）
let totalW = 0;
let rowAt = [];      // 表示の行 → 論理の行
let rowPos = [];     // 論理の行 → 表示の行（削除した行は -1）
let rowNodes = [];   // 論理の行 → ノードの添字
let rowInter = [];   // 論理の行 → 相互作用のエッジの添字
let cellNode = new Map();
let deadCol = new Set();
let selected = -1, selectedCol = -1, drag = null, pending = null;
let lastDrawn = '';

const vp = document.getElementById('vp');
const spacer = document.getElementById('spacer');
const layer = document.getElementById('layer');
const statusEl = document.getElementById('status');

// ---- 文字の幅（Canvas の measureText。SVG でも同じ値を使う） ----
const mctx = document.createElement('canvas').getContext('2d');
mctx.font = FONT;
const fitCache = new Map();
function fit(s, w) {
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
function colWidth(c) { return c < 5 ? FIXW[c] : CHARW; }
function recalcCols() {
  colX = new Array(vm.columns.length).fill(-1);
  let x = 0;
  for (const c of colOrder) { colX[c] = x; x += colWidth(c); }
  totalW = x;
}
function recalcRows() {
  rowPos = new Array(rowNodes.length).fill(-1);
  rowAt.forEach((lr, dr) => { rowPos[lr] = dr; });
}
function resizeSpacer() {
  spacer.style.width = totalW + 'px';
  spacer.style.height = (HEADH + rowAt.length * ROWH) + 'px';
}
function indexModel() {
  rowNodes = Array.from({ length: vm.rows }, () => []);
  rowInter = Array.from({ length: vm.rows }, () => []);
  vm.nodes.forEach((n, i) => { rowNodes[n.row].push(i); cellNode.set(n.row * 4096 + n.col, i); });
  vm.interactions.forEach((e, i) => { rowInter[vm.nodes[e.a].row].push(i); });
  colOrder = vm.columns.map((_, i) => i);
  rowAt = Array.from({ length: vm.rows }, (_, i) => i);
  recalcCols(); recalcRows(); resizeSpacer();
}
const alive = (i) => { const n = vm.nodes[i]; return n && !n.dead && !deadCol.has(n.col) && rowPos[n.row] >= 0; };
function sx_(c, sx) { return c < 3 ? colX[c] : colX[c] - sx; }
function nodeRect(i, sx, sy) {
  const n = vm.nodes[i];
  return { x: sx_(n.col, sx) + 3, y: HEADH + rowPos[n.row] * ROWH - sy + 3, w: colWidth(n.col) - 6, h: ROWH - 6 };
}
function nodeStyle(n) {
  if (n.kind === 'character') {
    const col = vm.columns[n.col];
    return { fill: col.color + '22', stroke: col.color };
  }
  return { fill: C.node, stroke: C.nodeStroke };
}

// ---- 描く命令の列 ----
// op: {t:'rect',x,y,w,h,f,s,r,L} {t:'path',d,s,w,dash,L} {t:'text',x,y,s,f,L,b} {t:'circle',x,y,r,f,L}
// L はレイヤー（0 本体・1 左の固定列・2 写像のエッジ・3 見出し・4 重ね描き）。svgfull ではレイヤーごとに分ける
function buildOps(sx, sy, W, H, r0, r1, full) {
  const ops = [];
  const xMin = full ? -1e9 : LEFTW - CHARW, xMax = full ? 1e9 : W;
  // 0: 本体（Mapping・World・人物の列）
  ops.push({ t: 'rect', x: LEFTW, y: HEADH, w: Math.max(0, (full ? totalW : W) - LEFTW), h: (full ? rowAt.length * ROWH : H), f: C.bg, L: 0 });
  let d = '';
  for (let dr = r0; dr <= r1; dr++) { const y = HEADH + (dr + 1) * ROWH - sy + 0.5; d += `M${LEFTW} ${y}H${full ? totalW : W}`; }
  for (const c of colOrder) {
    if (c < 3) continue;
    const x = colX[c] - sx + colWidth(c) - 0.5;
    if (x < LEFTW || x > xMax) continue;
    d += `M${x} ${HEADH + r0 * ROWH - sy}V${HEADH + (r1 + 1) * ROWH - sy}`;
  }
  ops.push({ t: 'path', d, s: C.grid, w: 1, L: 0 });
  // 相互作用（人物の列の間の横のオレンジの線）
  for (let dr = r0; dr <= r1; dr++) {
    for (const ei of rowInter[rowAt[dr]] || []) {
      const e = vm.interactions[ei];
      if (!alive(e.a) || !alive(e.b)) continue;
      const a = nodeRect(e.a, sx, sy), b = nodeRect(e.b, sx, sy);
      const [l, r] = a.x < b.x ? [a, b] : [b, a];
      const y = a.y + a.h / 2;
      ops.push({ t: 'path', d: `M${l.x + l.w} ${y}H${r.x}`, s: C.orange, w: 2, L: 0 });
    }
  }
  const leftOps = [];
  for (let dr = r0; dr <= r1; dr++) {
    for (const i of rowNodes[rowAt[dr]]) {
      if (!alive(i)) continue;
      const n = vm.nodes[i];
      const r = nodeRect(i, sx, sy);
      if (n.col >= 3 && (r.x + r.w < xMin || r.x > xMax)) continue;
      const st = nodeStyle(n);
      const o = { t: 'node', x: r.x, y: r.y, w: r.w, h: r.h, f: st.fill, s: st.stroke, text: n.title, badge: n.badge, L: n.col < 3 ? 1 : 0 };
      (n.col < 3 ? leftOps : ops).push(o);
    }
  }
  // 1: 左に固定する列（背景で本体を隠す）
  ops.push({ t: 'rect', x: 0, y: HEADH, w: LEFTW, h: full ? rowAt.length * ROWH : H, f: C.bg, L: 1 });
  d = '';
  for (let dr = r0; dr <= r1; dr++) { const y = HEADH + (dr + 1) * ROWH - sy + 0.5; d += `M${FIXW[0]} ${y}H${LEFTW}`; }
  for (const x of [STRIP[1], STRIP[2], FIXW[0], FIXW[0] + FIXW[1], LEFTW]) d += `M${x - 0.5} ${HEADH + r0 * ROWH - sy}V${HEADH + (r1 + 1) * ROWH - sy}`;
  ops.push({ t: 'path', d, s: C.grid, w: 1, L: 1 });
  for (const b of vm.bands) {
    if (b.dead) continue;
    const a = rowPos[b.row_start], z = rowPos[b.row_end];
    if (a < 0 || z < 0) continue;
    const top = Math.min(a, z), bot = Math.max(a, z);
    if (bot < r0 || top > r1) continue;
    const x = STRIP[b.level] + 2, w = STRIP[b.level + 1] - STRIP[b.level] - 4;
    const y0 = HEADH + top * ROWH - sy + 2, y1 = HEADH + (bot + 1) * ROWH - sy - 2;
    ops.push({ t: 'rect', x, y: y0, w, h: y1 - y0, f: C.band[b.level], s: C.sep, r: 3, L: 1 });
    const ty = full ? y0 + 11 : Math.min(Math.max(y0, HEADH) + 11, y1 - 9);
    ops.push({ t: 'text', x: x + 4, y: ty, s: fit(b.title, w - 8), f: b.level === 2 ? C.text : C.muted, L: 1 });
  }
  for (const o of leftOps) ops.push(o);
  // 2: 写像のエッジ（stage → Mapping 列 → Shot／Understanding）。本体の側の点は左の固定列にはみ出さない
  const mapX = colX[3];
  for (const e of vm.map_edges) {
    if (!alive(e.a) || !alive(e.b) || deadCol.has(3)) continue;
    const ra = rowPos[vm.nodes[e.a].row], rb = rowPos[vm.nodes[e.b].row];
    if (Math.max(ra, rb) < r0 || Math.min(ra, rb) > r1) continue;
    const a = nodeRect(e.a, sx, sy), b = nodeRect(e.b, sx, sy);
    const clamp = (x) => Math.max(LEFTW, x);
    const ya = a.y + a.h / 2, yb = b.y + b.h / 2;
    const x1 = clamp(a.x), x2 = clamp(mapX - sx + FIXW[3]), x3 = clamp(mapX - sx);
    // 見えている縦の範囲に切ってから描く（画面の外の長い線を点線に刻まない。svgfull は全体を描く）
    const pts = [[x1, ya], [x2, ya], [x3, yb], [b.x + b.w, yb]];
    let dd = '';
    for (let k = 0; k < 3; k++) {
      const s = full ? [pts[k], pts[k + 1]] : clipY(pts[k], pts[k + 1], HEADH - 2, H + 2);
      if (s) dd += `M${s[0][0]} ${s[0][1]}L${s[1][0]} ${s[1][1]}`;
    }
    if (dd) ops.push({ t: 'path', d: dd, s: e.blue ? C.blue : C.gray, w: 1.2, dash: '4 3', L: 2 });
  }
  // 3: 見出し（上に固定）
  ops.push({ t: 'rect', x: 0, y: 0, w: full ? Math.max(W, totalW) : W, h: HEADH, f: C.head, L: 3 });
  ops.push({ t: 'path', d: `M0 ${HEADH - 0.5}H${full ? totalW : W}M${LEFTW - 0.5} 0V${HEADH}`, s: C.sep, w: 1, L: 3 });
  for (const c of colOrder) {
    const x = c < 3 ? colX[c] : colX[c] - sx;
    if (c >= 3 && (x + colWidth(c) < LEFTW || x > xMax)) continue;
    const col = vm.columns[c];
    if (c === selectedCol) ops.push({ t: 'rect', x: x + 1, y: 2, w: colWidth(c) - 2, h: HEADH - 4, f: C.ghost, r: 4, L: 3 });
    if (col.kind === 'character') {
      ops.push({ t: 'circle', x: x + 12, y: HEADH / 2, r: 5, f: col.color, L: 3 });
      ops.push({ t: 'text', x: x + 22, y: HEADH / 2, s: fit(col.title, colWidth(c) - 28), f: C.text, b: 1, L: 3 });
    } else {
      ops.push({ t: 'text', x: x + 8, y: HEADH / 2, s: fit(t(col.title), colWidth(c) - 12), f: C.text, b: 1, L: 3 });
    }
  }
  return ops;
}

// 線分を y の範囲に切る（範囲の外なら null）
function clipY(a, b, y0, y1) {
  if ((a[1] < y0 && b[1] < y0) || (a[1] > y1 && b[1] > y1)) return null;
  if (a[1] === b[1]) return [a, b];
  const at = (y) => [a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]), y];
  const f = (p) => (p[1] < y0 ? at(y0) : p[1] > y1 ? at(y1) : p);
  return [f(a), f(b)];
}

// 4: 重ね描き（選択・ドラッグの仮の位置）。画面の座標
function overlayOps(sx, sy, W, H) {
  const ops = [];
  if (selected >= 0 && alive(selected)) {
    const r = nodeRect(selected, sx, sy);
    ops.push({ t: 'rect', x: r.x - 1.5, y: r.y - 1.5, w: r.w + 3, h: r.h + 3, s: C.sel, sw: 2, r: 5, L: 4 });
  }
  if (drag && drag.kind === 'row') {
    const gy = drag.y - ROWH / 2;
    ops.push({ t: 'rect', x: 0, y: gy, w: W, h: ROWH, f: C.ghost, s: C.sel, L: 4 });
    const y = HEADH + drag.to * ROWH - sy;
    ops.push({ t: 'path', d: `M0 ${y}H${W}`, s: C.sel, w: 3, L: 4 });
  }
  if (drag && drag.kind === 'col') {
    ops.push({ t: 'rect', x: drag.x - CHARW / 2, y: 0, w: CHARW, h: H, f: C.ghost, s: C.sel, L: 4 });
    const c = colOrder[drag.to];
    const x = c === undefined ? totalW - sx : colX[c] - sx;
    ops.push({ t: 'path', d: `M${x} 0V${H}`, s: C.sel, w: 3, L: 4 });
  }
  return ops;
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
          ctx.strokeStyle = o.s; ctx.lineWidth = o.w; ctx.setLineDash(o.dash ? o.dash.split(' ').map(Number) : []);
          ctx.stroke(new Path2D(o.d));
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
  return {
    paint(sx, sy, W, H, r0, r1) {
      dpr = window.devicePixelRatio || 1;
      if (cv.width !== Math.round(W * dpr) || cv.height !== Math.round(H * dpr)) {
        cv.width = Math.round(W * dpr); cv.height = Math.round(H * dpr);
        cv.style.width = W + 'px'; cv.style.height = H + 'px';
      }
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.textBaseline = 'middle';
      ctx.clearRect(0, 0, W, H);
      const ops = buildOps(sx, sy, W, H, r0, r1, false);
      draw(ops); draw(overlayOps(sx, sy, W, H));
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
        setA(el, 'x', o.x); setA(el, 'y', o.y); setA(el, 'width', o.w); setA(el, 'height', o.h);
        setA(el, 'rx', o.r || 0); setA(el, 'fill', o.f || 'none'); setA(el, 'stroke', o.s || 'none'); setA(el, 'stroke-width', o.sw || 1);
        break;
      case 'path':
        setA(el, 'd', o.d); setA(el, 'fill', 'none'); setA(el, 'stroke', o.s); setA(el, 'stroke-width', o.w);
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
function makeSvgBackend() {
  const svg = document.createElementNS(NS, 'svg');
  const g = document.createElementNS(NS, 'g'), ov = document.createElementNS(NS, 'g');
  svg.append(g, ov);
  layer.appendChild(svg);
  return {
    paint(sx, sy, W, H, r0, r1) {
      setA(svg, 'width', W); setA(svg, 'height', H);
      const ops = buildOps(sx, sy, W, H, r0, r1, false);
      applySvg(g, ops); applySvg(ov, overlayOps(sx, sy, W, H));
      return ops.length;
    },
  };
}
function makeSvgFullBackend() {
  const svg = document.createElementNS(NS, 'svg');
  const gs = [0, 1, 2, 3].map(() => document.createElementNS(NS, 'g'));
  const ov = document.createElementNS(NS, 'g');
  svg.append(...gs, ov);
  layer.appendChild(svg);
  let builtSx = null, count = 0, dirty = true;
  return {
    invalidate() { dirty = true; },
    paint(sx, sy, W, H) {
      setA(svg, 'width', W); setA(svg, 'height', H);
      if (dirty || builtSx !== sx) {
        // 全部の行を、縦のずれ 0 の座標で作る（横のスクロール・確定の操作のときだけ作り直す）
        const ops = buildOps(sx, 0, W, H, 0, rowAt.length - 1, true);
        for (let L = 0; L < 4; L++) applySvg(gs[L], ops.filter((o) => o.L === L));
        builtSx = sx; dirty = false; count = ops.length;
      }
      for (const L of [0, 1, 2]) setA(gs[L], 'transform', `translate(0 ${-sy})`);
      applySvg(ov, overlayOps(sx, sy, W, H));
      return count;
    },
  };
}

// ---- 1フレーム分を描く ----
let backend = null;
let lastOps = 0;
function frame(force) {
  if (!backend) return 0;
  const sx = vp.scrollLeft, sy = vp.scrollTop, W = vp.clientWidth, H = vp.clientHeight;
  const key = `${sx},${sy},${W},${H}`;
  if (!force && key === lastDrawn) return 0;
  lastDrawn = key;
  layer.style.width = W + 'px'; layer.style.height = H + 'px';
  const r0 = Math.max(0, Math.floor(sy / ROWH));
  const r1 = Math.min(rowAt.length - 1, Math.floor((sy + H - HEADH) / ROWH) + 1);
  lastOps = backend.paint(sx, sy, W, H, r0, r1);
  return lastOps;
}
function invalidate() { if (backend && backend.invalidate) backend.invalidate(); frame(true); }
vp.addEventListener('scroll', () => frame(false), { passive: true });
window.addEventListener('resize', () => frame(true));

// ---- 当たり判定 ----
function hit(clientX, clientY) {
  const r = layer.getBoundingClientRect();
  const x = clientX - r.left, y = clientY - r.top;
  const sx = vp.scrollLeft, sy = vp.scrollTop;
  let col = -1, di = -1;
  for (let k = 0; k < colOrder.length; k++) {
    const c = colOrder[k];
    const cx = c < 3 ? colX[c] : colX[c] - sx;
    if (c >= 3 && cx + colWidth(c) <= LEFTW) continue;
    if (x >= cx && x < cx + colWidth(c)) { col = c; di = k; break; }
  }
  if (y < HEADH) return { area: 'head', col, di, x, y };
  const dr = Math.floor((y - HEADH + sy) / ROWH);
  if (dr < 0 || dr >= rowAt.length) return { area: 'none', x, y };
  const lr = rowAt[dr];
  let node = col >= 0 ? cellNode.get(lr * 4096 + col) : undefined;
  if (node !== undefined && !alive(node)) node = undefined;
  let band = null;
  if (col === 0) {
    const level = x < STRIP[1] ? 0 : x < STRIP[2] ? 1 : 2;
    band = vm.bands.find((b) => !b.dead && b.level === level && Math.min(rowPos[b.row_start], rowPos[b.row_end]) <= dr && Math.max(rowPos[b.row_start], rowPos[b.row_end]) >= dr) || null;
  }
  return { area: 'body', col, di, dr, node, band, x, y };
}

// ---- ドラッグ（行・人物の列）。仮の位置を重ね描きし、離した時点で確定する ----
function dragBegin(kind, h) {
  if (kind === 'row') drag = { kind, from: h.dr, to: h.dr, y: h.y };
  else drag = { kind, from: h.di, to: h.di, x: h.x };
  frame(true);
}
function dragMove(x, y) {
  if (!drag) return;
  const sx = vp.scrollLeft, sy = vp.scrollTop;
  if (drag.kind === 'row') {
    drag.y = y;
    drag.to = Math.max(0, Math.min(rowAt.length, Math.round((y - HEADH + sy) / ROWH)));
  } else {
    drag.x = x;
    let to = colOrder.length;
    for (let k = 5; k < colOrder.length; k++) {
      const c = colOrder[k];
      if (x < colX[c] - sx + CHARW / 2) { to = k; break; }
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
    const [c] = colOrder.splice(d.from, 1);
    colOrder.splice(d.to > d.from ? d.to - 1 : d.to, 0, c);
    recalcCols();
  }
  invalidate();
}

layer.addEventListener('pointerdown', (e) => {
  if (e.button !== 0) return;
  const h = hit(e.clientX, e.clientY);
  pending = { h, x0: e.clientX, y0: e.clientY };
  layer.setPointerCapture(e.pointerId);
});
layer.addEventListener('pointermove', (e) => {
  if (pending && !drag) {
    const dx = e.clientX - pending.x0, dy = e.clientY - pending.y0;
    const h = pending.h;
    if (Math.abs(dy) > 4 && h.area === 'body' && (h.col === 1 || h.col === 2)) dragBegin('row', h);
    else if (Math.abs(dx) > 4 && h.area === 'head' && h.col >= 5) dragBegin('col', h);
  }
  if (drag) { const r = layer.getBoundingClientRect(); dragMove(e.clientX - r.left, e.clientY - r.top); }
});
layer.addEventListener('pointerup', () => {
  if (drag) { dragEnd(true); pending = null; return; }
  const p = pending; pending = null;
  if (!p) return;
  const h = p.h;
  if (h.area === 'head' && h.col >= 0) { selectedCol = h.col; selected = -1; frame(true); return; }
  if (h.area === 'body' && h.node !== undefined) { selected = h.node; selectedCol = h.col; openPopup({ node: h.node }); return; }
  if (h.area === 'body' && h.band) { openPopup({ band: h.band }); return; }
  selected = -1; frame(true);
});
window.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && drag) { dragEnd(false); }
});

// ---- ポップアップ（タイトルだけを表に出し、詳細はここで表示・編集。R-043） ----
const popup = document.getElementById('popup');
const pt = document.getElementById('pt'), pb = document.getElementById('pb');
let editing = null;
function openPopup(target) {
  editing = target;
  const item = target.node !== undefined ? vm.nodes[target.node] : target.band;
  pt.value = item.title; pb.value = item.body;
  let x = 300, y = 120;
  if (target.node !== undefined) {
    const r = nodeRect(target.node, vp.scrollLeft, vp.scrollTop);
    const lr = layer.getBoundingClientRect();
    x = lr.left + r.x; y = lr.top + r.y + r.h + 4;
  }
  popup.hidden = false;
  const pw = popup.offsetWidth, ph = popup.offsetHeight;
  if (x + pw > window.innerWidth - 8) x = window.innerWidth - pw - 8;
  if (y + ph > window.innerHeight - 8) y = Math.max(8, y - ph - ROWH - 8);
  popup.style.left = Math.max(8, x) + 'px'; popup.style.top = y + 'px';
  pt.focus();
  frame(true);
}
function closePopup() { popup.hidden = true; editing = null; }
async function savePopup() {
  if (!editing) return null;
  const target = editing;
  const item = target.node !== undefined ? vm.nodes[target.node] : target.band;
  const res = await invoke('update_item', { id: item.id, title: pt.value, body: pb.value });
  item.title = res.title; item.body = res.body;
  closePopup(); invalidate();
  return res;
}
pt.addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && !e.isComposing && e.keyCode !== 229) { e.preventDefault(); savePopup(); }
  if (e.key === 'Escape' && !e.isComposing) closePopup();
});
pb.addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && (e.metaKey || e.ctrlKey) && !e.isComposing) { e.preventDefault(); savePopup(); }
  if (e.key === 'Escape' && !e.isComposing) closePopup();
});
document.getElementById('psave').addEventListener('click', savePopup);
document.getElementById('pcancel').addEventListener('click', closePopup);

// ---- 行・列の追加と削除 ----
function topRow() { return Math.max(0, Math.floor(vp.scrollTop / ROWH)); }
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
  colOrder.push(i); recalcCols(); resizeSpacer(); selectedCol = i; invalidate();
  return i;
}
function deleteColumn() {
  if (selectedCol < 5) return false;
  colOrder = colOrder.filter((c) => c !== selectedCol); deadCol.add(selectedCol);
  recalcCols(); resizeSpacer(); selectedCol = -1; invalidate();
  return true;
}
document.getElementById('btn-add-row').addEventListener('click', addRow);
document.getElementById('btn-del-row').addEventListener('click', deleteRow);
document.getElementById('btn-add-col').addEventListener('click', addColumn);
document.getElementById('btn-del-col').addEventListener('click', deleteColumn);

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
  const W = vp.clientWidth;
  const startRow = topRow() + 2, lr = rowAt[startRow];
  dragBegin('row', { dr: startRow, y: HEADH + 2.5 * ROWH });
  await runFrames('drag_row', 3, (el) => dragMove(LEFTW / 2, HEADH + 2.5 * ROWH + Math.min(el * 200, vp.clientHeight - 4 * ROWH - HEADH)));
  dragEnd(true);
  const rowMoved = rowPos[lr] !== startRow;
  const fromDi = 5, c = colOrder[fromDi];
  dragBegin('col', { di: fromDi, x: colX[c] - vp.scrollLeft + CHARW / 2 });
  await runFrames('drag_col', 3, (el) => dragMove(LEFTW + 300 + Math.min(el * 150, W - LEFTW - 360), HEADH / 2));
  dragEnd(true);
  const colMoved = colOrder.indexOf(c) !== fromDi;
  // 追加・削除
  selected = -1; const ni = addRow(); const added = rowPos[vm.nodes[ni].row] >= 0;
  selected = ni; const delOk = deleteRow();
  const ci = addColumn(); selectedCol = ci; const delColOk = deleteColumn();
  log(`drag_result row_moved=${rowMoved} col_moved=${colMoved} add_row=${added} delete_row=${delOk} add_col=${ci > 0} delete_col=${delColOk}`);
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

async function main() {
  cfg = await invoke('config');
  // 窓の中の切り替え（?render=svg|canvas|svgfull）。環境変数の指定より優先する
  const qr = new URLSearchParams(location.search).get('render');
  if (qr) cfg.render = qr;
  const sel = document.getElementById('render-mode');
  if (['svg', 'canvas', 'svgfull'].includes(cfg.render)) sel.value = cfg.render;
  else sel.hidden = true;
  sel.addEventListener('change', () => { location.search = '?render=' + sel.value; });
  document.getElementById('title').textContent = 'terastory S0';
  document.getElementById('version').textContent = 'v' + cfg.version;
  for (const [id, k] of [['btn-add-row', 'addRow'], ['btn-del-row', 'delRow'], ['btn-add-col', 'addCol'], ['btn-del-col', 'delCol'],
    ['lbl-title', 'title'], ['lbl-body', 'details'], ['psave', 'save'], ['pcancel', 'cancel']]) document.getElementById(id).textContent = t(k);
  const t0 = performance.now();
  if (cfg.render !== 'empty') {
    const buf = await invoke('load_view');
    const t1 = performance.now();
    vm = JSON.parse(new TextDecoder().decode(buf));
    const t2 = performance.now();
    indexModel();
    backend = cfg.render === 'canvas' ? makeCanvasBackend() : cfg.render === 'svgfull' ? makeSvgFullBackend() : makeSvgBackend();
    frame(true);
    const t3 = performance.now();
    statusEl.textContent = `${t('ready')} — ${rowAt.length} ${t('rows')} · ${cfg.render}`;
    log(`load mode=${cfg.render} ipc_ms=${(t1 - t0).toFixed(1)} parse_ms=${(t2 - t1).toFixed(1)} first_render_ms=${(t3 - t2).toFixed(1)} rows=${vm.rows} nodes=${vm.nodes.length} map_edges=${vm.map_edges.length} dom_nodes=${document.getElementsByTagName('*').length}`);
  } else {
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
    vp.scrollTop = 40 * ROWH; frame(true);
    if (cfg.auto.includes('shotpopup')) { const c = rowNodes[rowAt[42]].find(alive); if (c !== undefined) { selected = c; openPopup({ node: c }); } }
    await raf(); await raf(); await sleep(300);
    await invoke('take_snapshot', { path: cfg.snapshot });
    await sleep(1500);
  }
  if (cfg.quit_after_auto) { await sleep(cfg.snapshot ? 0 : 15000); invoke('quit'); }
}
main().catch((e) => log('error ' + String(e && e.stack || e)));
