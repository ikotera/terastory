#!/usr/bin/env python3
"""Story-time × world-line view (proposed fix for P1/P9/P10) — sample: Madoka Magica.

Output: 12-madoka-storytime.html. Days and loop contents are approximate (paraphrased summary).
"""
import html
import pathlib

OUT = pathlib.Path(__file__).resolve().parent / "12-madoka-storytime.html"
W, X0, X1 = 920, 160, 800
DAYS = 32  # day -1 .. 31


def X(d):
    return X0 + (d + 1) / DAYS * (X1 - X0)


ROWS = [("L1", "Loop 1"), ("L2", "Loop 2"), ("L3", "Loop 3"), ("L4", "Loop 4"),
        ("M", "Main (Ep 1–9, 11–12)"), ("R", "Rewritten world")]
RY = {k: 78 + i * 80 for i, (k, _) in enumerate(ROWS)}
COL = {"madoka": "#d6409f", "homura": "#6e56cf", "sayaka": "#3e63dd", "mami": "#d29922", "kyoko": "#e5484d",
       "qb": "#7d8590", "witch": "#978365"}
# (row, day, who, label, discourse label, above?)
EV = [
    ("L1", 1, "madoka", "まどかが救う", "Ep10", 1), ("L1", 30, "witch", "まどか死亡", "Ep10", 0), ("L1", 30.6, "homura", "ほむら契約", "", 1),
    ("L2", 2, "homura", "共に戦う", "Ep10", 1), ("L2", 30, "madoka", "まどか魔女化", "Ep10", 0),
    ("L3", 3, "homura", "警告が届かない", "Ep10", 1), ("L3", 20, "mami", "マミ錯乱", "Ep10", 0), ("L3", 30, "homura", "まどかを撃つ", "Ep10", 1),
    ("L4", 4, "homura", "独りで戦う", "Ep10", 1), ("L4", 30, "madoka", "最悪の魔女", "Ep10", 1),
    ("M", -0.6, "madoka", "夢", "Ep1", 0), ("M", 1, "homura", "転校", "Ep1", 0), ("M", 5, "mami", "マミの死", "Ep3", 1),
    ("M", 7, "sayaka", "さやか契約", "Ep4", 0), ("M", 12, "sayaka", "ジェム＝魂", "Ep6", 1), ("M", 18, "sayaka", "さやか魔女化", "Ep8", 0),
    ("M", 20, "kyoko", "杏子の心中", "Ep9", 1), ("M", 29, "homura", "ワルプルギス", "Ep11", 0), ("M", 30.5, "madoka", "まどかの願い", "Ep12", 1),
    ("R", 18, "sayaka", "さやかが救われる", "Ep12", 0), ("R", 31, "homura", "ほむらだけが覚える", "Ep12", 0),
]


def T(x, y, s, cls="", anchor="start", style=""):
    c = f' class="{cls}"' if cls else ""
    st = f' style="{style}"' if style else ""
    return f'<text x="{x:.1f}" y="{y:.1f}" text-anchor="{anchor}"{c}{st}>{html.escape(s)}</text>'


s = []
s.append('<defs>' + "".join(
    f'<marker id="a{k}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="9" markerHeight="9" markerUnits="userSpaceOnUse" '
    f'orient="auto"><path d="M0,1L10,5L0,9z" style="fill:{c}"/></marker>'
    for k, c in {"h": "#6e56cf", "r": "#978365", "f": "#8e4ec6", "d": "#f76b15"}.items()) + '</defs>')
# axis
for d in (0, 5, 10, 15, 20, 25, 30):
    s.append(f'<line x1="{X(d):.1f}" y1="34" x2="{X(d):.1f}" y2="{RY["R"] + 26}" class="grid" style="stroke-dasharray:2 4"/>')
    s.append(T(X(d), 28, f"day {d}", "mu", "middle"))
s.append(T(X0, 12, "Story time → (days from Homura's transfer to Walpurgisnacht, approximate)", "mu"))
for k, n in ROWS:
    y = RY[k]
    s.append(f'<line x1="{X0}" y1="{y}" x2="{X1}" y2="{y}" style="stroke:var(--bd);stroke-width:{3 if k == "M" else 1.5}"/>')
    s.append(T(10, y + 5, n, "b" if k == "M" else ""))
# rewritten world covers all time
s.append(f'<rect x="{X0}" y="{RY["R"] - 14}" width="{X1 - X0}" height="28" rx="4" '
         'style="fill:rgba(151,131,101,.14);stroke:#978365;stroke-dasharray:6 4"/>')
# Homura's rewinds (end of loop -> start of next)
order = ["L1", "L2", "L3", "L4", "M"]
for a, b in zip(order, order[1:]):
    y1, y2 = RY[a], RY[b]
    s.append(f'<line x1="{X1 + 2}" y1="{y1}" x2="{X1 + 22}" y2="{y1}" style="stroke:#6e56cf;stroke-width:1.6"/>')
    s.append(f'<path d="M{X1 + 22},{y1} L{X1 + 22},{y1 + 40} L{X0 - 12},{y1 + 40} L{X0 - 12},{y2} L{X0 - 2},{y2}" '
             'style="fill:none;stroke:#6e56cf;stroke-width:1.2;stroke-dasharray:2 4;opacity:.8" marker-end="url(#ah)"/>')
s.append(T(X1 + 26, RY["L1"] + 36, "rewind", "", "start", "fill:#6e56cf"))
# retro change: wish -> whole rewritten world
s.append(f'<line x1="{X(30.5):.1f}" y1="{RY["M"] + 6}" x2="{X(30.5):.1f}" y2="{RY["R"] - 15}" '
         'style="stroke:#978365;stroke-width:2.2" marker-end="url(#ar)"/>')
s.append(T(X(30.5) - 8, RY["R"] - 22, "wish replaces all time", "", "end", "fill:#978365"))
# foreshadow: dream (Main, Ep1) -> end of Loop 4
xd, yl = X(-0.6), RY["L4"] + 34
s.append(f'<path d="M{xd:.1f},{RY["M"] - 7} L{xd:.1f},{yl + 12} Q{xd:.1f},{yl} {xd + 12:.1f},{yl} L{X(30) - 12:.1f},{yl} Q{X(30):.1f},{yl} {X(30):.1f},{yl - 12} L{X(30):.1f},{RY["L4"] + 8}" '
         'style="fill:none;stroke:#8e4ec6;stroke-width:2;stroke-dasharray:6 4" marker-end="url(#af)"/>')
s.append(T(X(14), RY["L4"] + 28, "foreshadow: Ep1 dream → paid off by loop 4 ending (earlier in story time)", "", "middle", "fill:#8e4ec6"))
# events
for row, d, who, lab, ep, up in EV:
    x, y = X(d), RY[row]
    s.append(f'<circle cx="{x:.1f}" cy="{y}" r="5.5" style="fill:{COL[who]}"/>')
    ly = y - 10 if up else y + 20
    anc = "end" if d >= 29 else ("start" if d <= 1.5 else "middle")
    ax = x + 6 if anc == "end" else (x - 6 if anc == "start" else x)
    if d < 0:
        anc, ax = "end", x - 8
    s.append(f'<text x="{ax:.1f}" y="{ly}" text-anchor="{anc}">{html.escape(lab)}<tspan class="mu sm"> {ep}</tspan></text>')
H = RY["R"] + 44
CSS = """
:root{--fg:var(--foreground,#1f2328);--mu:var(--muted-foreground,#656d76);--bd:var(--border,#d0d7de)}
@media (prefers-color-scheme:dark){:root{--fg:var(--foreground,#e6edf3);--mu:var(--muted-foreground,#9198a1);--bd:var(--border,#3d444d)}}
.w{color:var(--fg)} h3{font-size:15px;margin:0 0 4px} p{font-size:13px;color:var(--mu);margin:0 0 8px;line-height:1.5}
svg{display:block;width:100%;height:auto} svg text{font-size:13px;fill:var(--fg)} svg text.mu{fill:var(--mu)} svg text.sm{font-size:12px}
svg text.b{font-weight:600} svg .grid{stroke:var(--bd);fill:none}
ul{font-size:12.5px;line-height:1.6;margin:6px 0 0;padding-left:18px}
"""
doc = f"""<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Story-time view — Madoka Magica</title><style>{CSS}</style></head>
<body><div class="w"><h3>Story-time × world-line view (proposed fix for P1 · P9 · P10)</h3>
<p>同じ出来事を、語り順ではなく物語内時間で並べ、周回（世界線）を縦に積む。灰字は語り順（話数）。第10話の回想が本編より前の4本の世界線にまたがること、冒頭の夢の回収先が物語内時間では過去であること、第12話の願いが全時間を置き換えることが一目で分かる。</p>
<svg viewBox="0 0 {W} {H}" role="img" aria-label="story time view">{''.join(s)}</svg>
<ul><li>試作で描いた周回は第10話で描かれる4本だけ（作中では、より多く繰り返したことが示唆される）。日付は概略。</li>
<li>タイムライン（語り順）と、このビューを同じデータから切り替え・並置するのが対策案。両方で同じ項目を選べるようにする。</li></ul>
</div></body></html>"""
OUT.write_text(doc, encoding="utf-8")
print(OUT.name)
