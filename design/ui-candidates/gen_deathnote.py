#!/usr/bin/env python3
"""terastory の UI 候補モックを生成する（例題: 漫画『デスノート』第一部）。

出力: deathnote-part1/*.html（自己完結の HTML。Hermes の ::preview でそのまま表示できる）
巻・場面の位置は記憶に基づく概略で、正確な話数の対応表ではない。
"""
import html
import math
import pathlib

OUT = pathlib.Path(__file__).resolve().parent / "deathnote-part1"
OUT.mkdir(exist_ok=True)

RED = "#e5484d"; ORANGE = "#f76b15"; GREEN = "#30a46c"; PINK = "#d6409f"
PURPLE = "#8e4ec6"; AMBER = "#d29922"; GRAY = "#8b949e"; BLUE = "#3e63dd"
TEAL = "#12a594"; LIME = "#65a30d"

CSS = """
:root{--fg:var(--foreground,#1f2328);--mu:var(--muted-foreground,#656d76);--bd:var(--border,#d0d7de);--cd:var(--card,#f6f8fa)}
@media (prefers-color-scheme:dark){:root{--fg:var(--foreground,#e6edf3);--mu:var(--muted-foreground,#9198a1);--bd:var(--border,#3d444d);--cd:var(--card,#151b23)}}
.wrap{color:var(--fg)}
h3{font-size:17px;font-weight:600;margin:0 0 4px}
p.lead{font-size:14px;line-height:1.55;color:var(--mu);margin:0 0 10px}
svg{display:block;width:100%;height:auto}
svg text{font-size:17px;fill:var(--fg)}
svg text.mu{fill:var(--mu)}
svg text.sm{font-size:15px}
svg text.h{font-size:18px;font-weight:600}
svg text.b{font-weight:600}
svg .grid{stroke:var(--bd);stroke-width:1;fill:none}
svg .frame{stroke:var(--bd);stroke-width:1;fill:none}
svg .card{stroke:var(--bd);stroke-width:1;fill:var(--cd)}
svg .fgline{stroke:var(--fg);fill:none}
svg .fgfill{fill:var(--fg)}
.legend{font-size:13px;line-height:1.7;margin-top:8px}
.legend .k{display:inline-block;margin-right:16px;white-space:nowrap}
.sw{display:inline-block;width:24px;height:0;border-top:3px solid;vertical-align:middle;margin-right:6px}
.dot{display:inline-block;width:12px;height:12px;border-radius:3px;vertical-align:-1px;margin-right:6px;box-sizing:border-box}
ul.notes{font-size:13px;line-height:1.6;margin:6px 0 0;padding-left:0;list-style:none}
.caveat{font-size:12.5px;color:var(--mu);margin-top:6px;line-height:1.5}
"""

MARK = {"red": RED, "orange": ORANGE, "pink": PINK, "purple": PURPLE,
        "amber": AMBER, "blue": BLUE, "gray": GRAY}


def esc(s):
    return html.escape(str(s), quote=True)


def T(x, y, s, cls="", anchor="start", style=""):
    c = f' class="{cls}"' if cls else ""
    st = f' style="{style}"' if style else ""
    return f'<text x="{x:.1f}" y="{y:.1f}" text-anchor="{anchor}"{c}{st}>{esc(s)}</text>'


def defs():
    m = "".join(
        f'<marker id="ar-{k}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="10" markerHeight="10" '
        f'markerUnits="userSpaceOnUse" orient="auto-start-reverse"><path d="M0,1L10,5L0,9z" style="fill:{c}"/></marker>'
        for k, c in MARK.items())
    return f"<defs>{m}</defs>"


def sw(color, label, style="solid"):
    return (f'<span class="k"><span class="sw" style="border-top-color:{color};border-top-style:{style}"></span>'
            f'{esc(label)}</span>')


def dot(fill, label, border="none"):
    return f'<span class="k"><span class="dot" style="background:{fill};border:{border}"></span>{esc(label)}</span>'


def rgba(hexc, a):
    h = hexc.lstrip("#")
    r, g, b = int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16)
    return f"rgba({r},{g},{b},{a})"


def notes(items):
    return '<ul class="notes">' + "".join(f"<li>{esc(i)}</li>" for i in items) + "</ul>"


def page(fname, title, lead, w, h, body, legend):
    svg = f'<svg viewBox="0 0 {w} {h}" role="img" aria-label="{esc(title)}">{defs()}{body}</svg>'
    doc = ('<!doctype html><html lang="ja"><head><meta charset="utf-8">'
           f'<title>{esc(title)}</title><style>{CSS}</style></head><body><div class="wrap">'
           f'<h3>{esc(title)}</h3><p class="lead">{esc(lead)}</p>{svg}'
           f'<div class="legend">{legend}</div></div></body></html>')
    (OUT / fname).write_text(doc, encoding="utf-8")


# ---------------------------------------------------------------- 1. 関係性
def fig1():
    FAC = {"kira": RED, "inv": BLUE, "god": TEAL, "other": GRAY, "third": LIME}
    POS = {"ryuk": (60, 90), "light": (145, 210), "L": (255, 140), "watari": (205, 70),
           "father": (235, 330), "A": (45, 200), "B": (60, 330), "higuchi": (145, 350)}
    LPOS = {"ryuk": "a", "light": "r", "L": "r", "watari": "r", "father": "b", "A": "a", "B": "b", "higuchi": "b"}
    ET = {"敵対": (RED, 3, None, None), "殺害": (RED, 3.2, None, "red"), "疑い": (ORANGE, 2.2, "6 4", "orange"),
          "協力": (GREEN, 2.4, None, None), "恋慕": (PINK, 2.4, None, "pink"), "利用": (PURPLE, 2.2, None, "purple"),
          "脅し": (AMBER, 2.2, "3 3", "amber"), "傍観": (GRAY, 1.8, "2 4", None)}

    def panel(ox, title, nodes, edges):
        s = [T(ox + 145, 22, title, "h", "middle"),
             f'<rect x="{ox + 1}" y="34" width="288" height="384" rx="8" class="frame"/>']
        for a, b, typ, off, num, *pos in edges:
            (x1, y1), (x2, y2) = POS[a], POS[b]
            dx, dy = x2 - x1, y2 - y1
            ln = math.hypot(dx, dy)
            ux, uy = dx / ln, dy / ln
            nx, ny = -uy, ux
            col, w, dash, mk = ET[typ]
            sx, sy = x1 + ux * 20 + nx * off + ox, y1 + uy * 20 + ny * off
            ex, ey = x2 - ux * 21 + nx * off + ox, y2 - uy * 21 + ny * off
            st = f"stroke:{col};stroke-width:{w};fill:none" + (f";stroke-dasharray:{dash}" if dash else "")
            m = f' marker-end="url(#ar-{mk})"' if mk else ""
            s.append(f'<line x1="{sx:.1f}" y1="{sy:.1f}" x2="{ex:.1f}" y2="{ey:.1f}" style="{st}"{m}/>')
            if num and pos:
                s.append(T(pos[0][0] + ox, pos[0][1], num, "sm b", "middle"))
            elif num:
                sg = 1 if off >= 0 else -1
                mx, my = (sx + ex) / 2 + nx * 15 * sg, (sy + ey) / 2 + ny * 15 * sg
                s.append(T(mx, my + 5, num, "sm b", "middle"))
        for key, (label, fac, sub, dead) in nodes.items():
            x, y = POS[key]
            x += ox
            col = FAC[fac]
            dash = ";stroke-dasharray:4 3" if dead else ""
            s.append(f'<circle cx="{x}" cy="{y}" r="16" style="fill:{rgba(col, .16)};stroke:{col};stroke-width:2{dash}"/>')
            p = LPOS[key]
            if p == "b":
                s.append(T(x, y + 36, label, "", "middle"))
                if sub:
                    s.append(T(x, y + 53, f"（{sub}）", "mu sm", "middle"))
            elif p == "a":
                s.append(T(x, y - 24, label, "", "middle"))
                if sub:
                    s.append(T(x, y - 41, f"（{sub}）", "mu sm", "middle"))
            else:  # right
                s.append(T(x + 22, y + 6, label, "", "start"))
                if sub:
                    s.append(T(x + 22, y + 24, f"（{sub}）", "mu sm", "start"))
        return "".join(s)

    p1 = panel(0, "1〜3巻：キラ対L", {
        "ryuk": ("リューク", "god", None, False), "light": ("月", "kira", None, False),
        "L": ("L", "inv", None, False), "watari": ("ワタリ", "inv", None, False),
        "father": ("父・総一郎", "inv", None, False), "A": ("レイ", "other", None, True),
        "B": ("ナオミ", "other", None, True)}, [
        ("light", "L", "敵対", 5, None), ("L", "light", "疑い", 5, "②"), ("ryuk", "light", "傍観", 0, None),
        ("light", "father", "利用", 0, "①"), ("father", "L", "協力", 0, None), ("L", "watari", "協力", 0, None),
        ("B", "light", "疑い", 5, None), ("light", "B", "殺害", 5, None), ("light", "A", "殺害", 0, None)])
    p2 = panel(315, "4〜6巻：監禁とヨツバ", {
        "ryuk": ("リューク", "god", None, False), "light": ("月", "kira", "記憶なし", False),
        "L": ("L", "inv", None, False), "watari": ("ワタリ", "inv", None, False),
        "father": ("父・総一郎", "inv", None, False), "A": ("レム", "god", None, False),
        "B": ("ミサ", "kira", "記憶なし", False), "higuchi": ("火口", "third", None, False)}, [
        ("light", "L", "協力", 5, "③"), ("L", "light", "疑い", 5, None), ("B", "light", "恋慕", 0, None),
        ("A", "B", "恋慕", 0, None), ("A", "light", "脅し", 5, "④"), ("light", "A", "利用", 5, "⑤"),
        ("father", "L", "協力", 0, None), ("L", "watari", "協力", 0, None), ("father", "light", "協力", 0, None),
        ("light", "higuchi", "敵対", 0, None), ("ryuk", "higuchi", "傍観", 0, "⑥", (118, 324))])
    p3 = panel(630, "7巻：記憶回復とLの死", {
        "ryuk": ("リューク", "god", None, False), "light": ("月", "kira", None, False),
        "L": ("L", "inv", None, True), "watari": ("ワタリ", "inv", None, True),
        "father": ("父・総一郎", "inv", None, False), "A": ("レム", "god", None, True),
        "B": ("ミサ", "kira", None, False), "higuchi": ("火口", "third", None, True)}, [
        ("light", "L", "敵対", 5, None), ("L", "light", "疑い", 5, None), ("light", "A", "利用", 5, "⑦", (95, 230)),
        ("A", "B", "恋慕", 0, None), ("B", "light", "恋慕", 5, None), ("light", "B", "利用", 5, None),
        ("light", "higuchi", "殺害", 0, "⑧"), ("A", "L", "殺害", 0, None), ("A", "watari", "殺害", 0, "⑨"),
        ("ryuk", "light", "傍観", 0, None), ("father", "L", "協力", 0, None), ("father", "light", "協力", 0, None)])
    legend = ("".join([sw(RED, "敵対"), sw(RED, "殺害（矢印）"), sw(ORANGE, "疑い", "dashed"), sw(GREEN, "協力・信頼"),
                       sw(PINK, "恋慕・献身"), sw(PURPLE, "利用・操作"), sw(AMBER, "脅し", "dotted"), sw(GRAY, "傍観", "dotted")])
              + "<br>" + "".join([dot(rgba(RED, .3), "キラ側"), dot(rgba(BLUE, .3), "捜査側"), dot(rgba(TEAL, .3), "死神"),
                                  dot(rgba(LIME, .3), "第三勢力"), dot(rgba(GRAY, .3), "その他"),
                                  dot("transparent", "点線の円＝その段階で死亡・消滅", f"1.5px dashed {GRAY}")])
              + notes(["① 月は父の捜査資料を盗み見て、警察の動きを先読みする。",
                       "② Lは入学式で正体を明かし、疑いを抱いたまま月に近づく。",
                       "③ 記憶を失った月はLと手錠でつながり、本気で捜査に協力する。",
                       "④ レムは「ミサを不幸にすれば殺す」と月を脅す。",
                       "⑤ 記憶を失う前の月が、ノートをレム経由でヨツバの人間へ渡す計画を仕込んでいる。",
                       "⑥ リュークはノートを追って火口の側にいる。",
                       "⑦ 記憶を取り戻した月は、ミサを守るにはLを殺すしかない状況へレムを追い込む。",
                       "⑧ 腕時計に隠したノートの切れ端で火口を殺す。",
                       "⑨ レムはLとワタリを殺し、死神の掟により灰になって消える。"])
              + '<div class="caveat">UI案1：関係図のスモールマルチプル。人物の位置を全フェーズで固定し、線の種類と太さの変化で関係の推移を読む。実装ではフェーズを時間スライダーにし、線をクリックするとその関係が変わった場面へ飛ぶ。</div>')
    page("01-relations.html", "UI案1　関係性ダイナミクス（フェーズ別の関係図）",
         "同じ配置の関係図を物語の段階ごとに並べる。どの関係が生まれ、反転し、消えるかが横並びで比べられる。",
         920, 425, p1 + p2 + p3, legend)


# ---------------------------------------------------------------- 2. タイムライン
def fig2():
    def vx(v):
        return 130 + v * 98.57

    s = []
    for i in range(1, 8):
        s.append(T(vx(i - .5), 22, f"{i}巻", "mu sm", "middle"))
    s.append(T(vx(7.45), 22, "第二部", "mu sm", "middle"))
    for i in range(0, 8):
        s.append(f'<line x1="{vx(i):.1f}" y1="30" x2="{vx(i):.1f}" y2="470" class="grid" style="stroke-dasharray:2 4"/>')
    acts = [(0, .4, "起"), (.4, 4.0, "承：FBI・ナオミ・Lの接近・第二のキラ"), (4.0, 6.1, "転：記憶喪失とヨツバ"),
            (6.1, 7.0, "結：Lの死")]
    s.append(T(12, 53, "起承転結", "b sm"))
    for a, b, lab in acts:
        s.append(f'<rect x="{vx(a) + 1:.1f}" y="34" width="{vx(b) - vx(a) - 2:.1f}" height="28" rx="4" class="card"/>')
        s.append(T((vx(a) + vx(b)) / 2, 53, lab, "sm", "middle"))

    lanes = [("月", RED), ("L", BLUE), ("ミサ・レム", PINK), ("リューク", TEAL), ("捜査・社会", AMBER), ("第三勢力", LIME)]
    top0, LH = 74, 66
    cys = []
    for i, (lab, col) in enumerate(lanes):
        t = top0 + i * LH
        cy = t + LH / 2
        cys.append(cy)
        s.append(f'<line x1="0" y1="{t}" x2="900" y2="{t}" class="grid"/>')
        s.append(f'<rect x="2" y="{cy - 12}" width="4" height="24" style="fill:{col}"/>')
        s.append(T(12, cy + 6, lab, "b"))
    s.append(f'<line x1="0" y1="{top0 + 6 * LH}" x2="900" y2="{top0 + 6 * LH}" class="grid"/>')

    def bar(li, a, b, lab, pos="a"):
        col = lanes[li][1]
        cy = cys[li]
        s.append(f'<rect x="{vx(a):.1f}" y="{cy - 6}" width="{vx(b) - vx(a):.1f}" height="12" rx="3" '
                 f'style="fill:{rgba(col, .16)};stroke:{col};stroke-width:1"/>')
        if lab:
            s.append(T((vx(a) + vx(b)) / 2, cy - 11 if pos == "a" else cy + 22, lab, "sm mu", "middle"))

    def ev(li, v, lab, pos, anchor):
        col = lanes[li][1]
        cy = cys[li]
        x = vx(v)
        s.append(f'<circle cx="{x:.1f}" cy="{cy}" r="5" style="fill:{col}"/>')
        tx = x - 6 if anchor == "start" else (x + 6 if anchor == "end" else x)
        s.append(T(tx, cy - 11 if pos == "a" else cy + 22, lab, "sm", anchor))

    bar(0, 4.2, 6.1, "記憶なし")
    bar(1, 4.6, 6.2, "手錠でつながる")
    bar(2, 4.25, 6.4, "記憶なし")
    bar(5, .55, .85, "FBI（レイ）")
    bar(5, 1.0, 1.4, "ナオミ", "b")
    bar(5, 4.5, 6.2, "ヨツバ／火口（第三のキラ）")
    for e in [(0, .1, "ノート入手", "a", "start"), (0, .85, "FBI12人を殺害", "b", "middle"),
              (0, 1.35, "ナオミを殺害", "a", "middle"), (0, 2.4, "捜査本部に参加", "b", "middle"),
              (0, 3.9, "自ら監禁", "a", "end"), (0, 4.2, "所有権放棄", "b", "start"),
              (0, 6.1, "記憶回復", "a", "end"), (0, 6.3, "火口を殺害", "b", "start"),
              (1, .35, "テイラー中継", "b", "start"), (1, 1.7, "「私はL」", "a", "middle"),
              (1, 2.0, "テニス対決", "b", "middle"), (1, 6.6, "13日ルール検証", "b", "end"), (1, 6.95, "死亡", "a", "end"),
              (2, 2.55, "第二のキラ", "a", "middle"), (2, 3.2, "月と接触", "b", "middle"),
              (2, 3.4, "ジェラスの話", "a", "start"), (2, 3.8, "拘束", "b", "middle"),
              (2, 4.25, "記憶放棄", "b", "start"), (2, 6.4, "ノート掘出し", "b", "end"), (2, 6.95, "レム消滅", "a", "end"),
              (3, .05, "人間界へ", "a", "start"), (3, .25, "「お前の名は俺が書く」", "b", "start"),
              (3, 1.6, "リンゴでカメラ探し", "a", "middle"), (3, 4.4, "ノートと共に火口へ", "b", "middle"),
              (3, 6.1, "月の元へ戻る", "a", "end"),
              (4, .4, "キラ信奉の広がり", "a", "start"), (4, .95, "FBI撤収", "b", "middle"),
              (4, 2.6, "さくらTV放送", "a", "middle"), (4, 4.7, "ヨツバ監視", "a", "middle"), (4, 6.2, "火口逮捕", "b", "middle")]:
        ev(*e)

    base = 665
    s.append(T(12, base - 60, "伏線→回収", "b"))
    s.append(f'<line x1="{vx(0):.1f}" y1="{base}" x2="900" y2="{base}" class="grid"/>')
    arcs = [("①", .85, 6.3, 135, False), ("②", 3.4, 6.95, 110, False), ("③", 4.25, 6.6, 55, True),
            ("④", 4.15, 6.4, 80, False), ("⑤", .25, None, 170, False), ("⑥", .15, 1.6, 50, False)]
    for num, a, b, h, hidden in arcs:
        x1 = vx(a)
        x2 = vx(b) if b is not None else 885
        mx = (x1 + x2) / 2
        st = f"stroke:{PURPLE};stroke-width:2;fill:none" + (";stroke-dasharray:6 4" if hidden else "")
        mk = ' marker-end="url(#ar-purple)"' if b is None else ""
        s.append(f'<path d="M{x1:.1f},{base} Q{mx:.1f},{base - 2 * h} {x2:.1f},{base}" style="{st}"{mk}/>')
        s.append(f'<circle cx="{x1:.1f}" cy="{base}" r="4.5" style="fill:none;stroke:{PURPLE};stroke-width:2"/>')
        if b is not None:
            s.append(f'<circle cx="{x2:.1f}" cy="{base}" r="5" style="fill:{PURPLE}"/>')
        s.append(T(mx, base - h - 8, num, "b", "middle"))
    s.append(T(898, base + 24, "第二部で回収", "mu sm", "end"))
    legend = (dot("transparent", "伏線（張る）", f"2px solid {PURPLE}") + dot(PURPLE, "回収")
              + sw(PURPLE, "読者にも伏せた伏線", "dashed")
              + notes(["① ノートは切れ端でも効く（財布に切れ端を忍ばせる）→ 腕時計の隠し部分の切れ端で火口を殺す。",
                       "② 死神ジェラスがミサを救って死んだ話と、レムの「ミサを不幸にすれば殺す」→ レムがLを殺して消える。",
                       "③ リュークに書かせた偽の掟（13日ルールなど）→ Lの検証を封じ、月とミサの嫌疑を晴らす。",
                       "④ 監禁前にノートを森に埋める → 記憶を失ったミサが掘り出し、記憶を取り戻す。",
                       "⑤ 第1話のリューク「お前が死ぬ時は俺がノートに名前を書く」→ 第二部の結末。",
                       "⑥ リンゴが切れると苦しむリューク → リンゴと引き換えに監視カメラの死角を探させる。"])
              + '<div class="caveat">UI案2：多層タイムライン。上から起承転結の帯、人物ごとのレーン（点＝出来事、帯＝状態の期間）、伏線の弧。弧は物語のどこで張りどこで回収するかを距離として見せる。レーンは人物・場所・勢力に切り替えられる想定。</div>')
    page("02-timeline.html", "UI案2　多層タイムライン（起承転結・人物レーン・伏線の弧）",
         "横軸は巻（語りの順）。誰が何をしたかと、伏線がどこで張られどこで回収されるかを同じ時間軸で重ねる。",
         920, 700, "".join(s), legend)


# ---------------------------------------------------------------- 3. 情報と視点
def fig3():
    X0, X1 = 230, 860
    W = (X1 - X0) / 7

    def vx(v):
        return X0 + v * W

    STY = {"K": f"fill:{rgba(BLUE, .7)};stroke:{BLUE}", "S": f"fill:{rgba(ORANGE, .45)};stroke:{ORANGE}",
           "F": f"fill:{rgba(GRAY, .3)};stroke:{GRAY};stroke-dasharray:3 2", "N": "fill:none;stroke:var(--bd)"}
    s = [T(12, 22, "A. 誰が・いつ・何を知っているか", "h")]
    for i in range(1, 8):
        s.append(T(vx(i - .5), 48, f"{i}巻", "mu sm", "middle"))
    K, S_, F, N = "K", "S", "F", "N"
    amn = [(0, 3.9, N), (3.9, 4.2, K), (4.2, 6.1, F), (6.1, 7, K)]
    groups = [
        ("秘密1：月がキラである", [
            ("読者", [(0, 7, K)], None),
            ("月", [(0, 4.2, K), (4.2, 6.1, F), (6.1, 7, K)], "②"),
            ("L", [(0, 1.5, N), (1.5, 7, S_)], "①"),
            ("ミサ", [(0, 3.2, N), (3.2, 4.25, K), (4.25, 6.4, F), (6.4, 7, K)], None),
            ("父", [(0, 7, N)], None)]),
        ("秘密2：第二のキラはミサである", [
            ("読者", [(0, 2.55, N), (2.55, 7, K)], None),
            ("月", [(0, 3.0, N), (3.0, 4.2, K), (4.2, 6.1, F), (6.1, 7, K)], None),
            ("L", [(0, 3.6, N), (3.6, 7, S_)], None)]),
        ("秘密3：月の記憶放棄の計画", [
            ("読者", [(0, 3.9, N), (3.9, 6.1, S_), (6.1, 7, K)], "③"),
            ("月", amn, None),
            ("リューク", [(0, 3.9, N), (3.9, 7, K)], None),
            ("L", [(0, 3.9, N), (3.9, 7, S_)], None)]),
        ("秘密4：13日ルールは偽である", [
            ("読者", [(0, 6.6, N), (6.6, 7, K)], "④"),
            ("月", amn, None),
            ("リューク", [(0, 3.9, N), (3.9, 7, K)], None),
            ("L", [(0, 6.3, N), (6.3, 7, S_)], None)]),
    ]
    y = 58
    g3_top = None
    for gi, (gt, rows) in enumerate(groups):
        if gi == 2:
            g3_top = y + 22
        s.append(T(12, y + 18, gt, "b"))
        y += 26
        for who, segs, mark in rows:
            s.append(T(X0 - 10, y + 13, who, "sm b" if who == "読者" else "sm", "end"))
            for a, b, st in segs:
                s.append(f'<rect x="{vx(a) + 1:.1f}" y="{y}" width="{vx(b) - vx(a) - 2:.1f}" height="15" rx="3" '
                         f'style="{STY[st]};stroke-width:1"/>')
            if mark:
                s.append(T(X1 + 26, y + 13, mark, "b", "middle"))
            y += 21
        y += 8
    s.append(f'<line x1="{vx(6.1):.1f}" y1="{g3_top}" x2="{vx(6.1):.1f}" y2="{y - 6}" class="fgline" '
             f'style="stroke-width:1.5;stroke-dasharray:5 3"/>')

    ys = y + 14
    s.append(T(12, ys + 20, "B. 視点の配分と緊張度（目分量）", "h"))
    base = ys + 200
    cx0 = 60
    cats = [("月", RED), ("L", BLUE), ("ミサ・レム", PINK), ("ヨツバ・火口", LIME), ("リューク", TEAL), ("その他", GRAY)]
    pov = [[.65, .15, 0, 0, .1, .1], [.45, .25, 0, 0, .1, .2], [.4, .3, .2, 0, .05, .05], [.35, .2, .3, 0, .05, .1],
           [.35, .35, .1, .15, 0, .05], [.25, .25, .15, .3, .05, 0], [.5, .25, .15, 0, .05, .05]]
    for i, shares in enumerate(pov):
        x = cx0 + i * 68
        yy = base
        for (cat, col), v in zip(cats, shares):
            if v <= 0:
                continue
            hg = v * 150
            s.append(f'<rect x="{x}" y="{yy - hg:.1f}" width="46" height="{hg:.1f}" '
                     f'style="fill:{rgba(col, .45)};stroke:{col};stroke-width:1"/>')
            yy -= hg
        s.append(T(x + 23, base + 20, f"{i + 1}巻", "mu sm", "middle"))
    tension = [.55, .7, .6, .8, .5, .65, 1.0]
    pts = " ".join(f"{cx0 + i * 68 + 23:.1f},{base - t * 150:.1f}" for i, t in enumerate(tension))
    s.append(f'<polyline points="{pts}" class="fgline" style="stroke-width:2.5"/>')
    for i, t in enumerate(tension):
        s.append(f'<circle cx="{cx0 + i * 68 + 23:.1f}" cy="{base - t * 150:.1f}" r="4" class="fgfill"/>')
    s.append(T(cx0 + 6 * 68 + 52, base - 150 + 6, "緊張度", "sm", "start"))

    ox, ow = 650, 220

    def px(v):
        return ox + v / 7 * ow

    def py(t):
        return base - t / 1.3 * 150

    s.append(T(600, ys + 20, "C. 語り順 × 物語内時間", "h"))
    s.append(f'<line x1="{ox}" y1="{base}" x2="{ox + ow}" y2="{base}" class="grid"/>')
    s.append(f'<line x1="{ox}" y1="{base}" x2="{ox}" y2="{base - 150}" class="grid"/>')
    s.append(f'<line x1="{px(0):.1f}" y1="{py(0):.1f}" x2="{px(7):.1f}" y2="{py(1):.1f}" class="fgline" style="stroke-width:2.5"/>')
    s.append(f'<line x1="{px(6.1):.1f}" y1="{py(6.1 / 7):.1f}" x2="{px(6.1):.1f}" y2="{py(3.9 / 7) + 2:.1f}" '
             f'style="stroke:{ORANGE};stroke-width:2;stroke-dasharray:5 3" marker-end="url(#ar-orange)"/>')
    s.append(T(px(6.1) + 8, py(.68) + 5, "回想", "sm", "start"))
    s.append(f'<line x1="{px(7):.1f}" y1="{py(1):.1f}" x2="{px(7):.1f}" y2="{py(1.28):.1f}" '
             f'style="stroke:{GRAY};stroke-width:2;stroke-dasharray:3 3" marker-end="url(#ar-gray)"/>')
    s.append(T(px(7) - 8, py(1.22) + 5, "第二部へ約5年", "sm mu", "end"))
    s.append(T(ox - 6, py(0) + 5, "2003年末", "sm mu", "end"))
    s.append(T(ox - 6, py(1) + 5, "2004年秋", "sm mu", "end"))
    s.append(T(px(.5), base + 20, "1巻", "mu sm", "middle"))
    s.append(T(px(6.5), base + 20, "7巻", "mu sm", "middle"))
    s.append(T(ox + ow / 2, base + 20, "語り順 →", "mu sm", "middle"))
    H = base + 32
    legend = ("".join([dot(rgba(BLUE, .7), "知っている"), dot(rgba(ORANGE, .45), "疑っている"),
                       dot(rgba(GRAY, .3), "忘れている", f"1px dashed {GRAY}"), dot("transparent", "知らない", "1px solid var(--bd)")])
              + "<br>B の色：" + "".join(dot(rgba(c, .45), n) for n, c in cats) + "　黒線＝緊張度"
              + notes(["① Lは月を疑うが確証がない。読者は答えを知っているので、場面はなぞ解きではなくサスペンスとして働く（劇的アイロニー）。",
                       "② 所有権を手放した月は自分が「知らない側」に移る。読者だけが前の月を覚えている。",
                       "③ 読者にも伏せられていた計画が、7巻の回想で明かされる（サプライズ）。点線は開示の時点。",
                       "④ 13日ルールが偽だと読者が知るのは、Lが検証に動く直前。",
                       "C：第一部はほぼ線形に進み、非線形の要素は計画を明かす回想くらい。回想や並行時間が多い作品ほど、この平面に戻る線・飛ぶ線が増える。"])
              + '<div class="caveat">UI案3：情報の非対称ボード。サプライズと劇的アイロニーは「読者の行」と「人物の行」の差として見える。B の視点配分と緊張度は作品の分析値ではなく目分量の概略。</div>')
    page("03-knowledge-pov.html", "UI案3　情報の非対称・視点・時間（サプライズの構造）",
         "秘密ごとに、読者と各人物が「知る・疑う・忘れる・知らない」のどれにいるかを並べる。下段は語り部の視点配分と、語り順と物語内時間のずれ。",
         920, H, "".join(s), legend)


# ---------------------------------------------------------------- 4. 世界の法則
def fig4():
    s = []
    boxes = [(10, 270, "死神界", "退屈と荒廃。死神は人の寿命で生きる"),
             (320, 280, "人間界・社会", "犯罪の減少、キラ信奉とさくらTV"),
             (640, 270, "捜査側", "L・ワタリ・日本警察・FBI")]
    for x, w, t, d in boxes:
        s.append(f'<rect x="{x}" y="8" width="{w}" height="64" rx="8" class="card"/>')
        s.append(T(x + 14, 33, t, "b"))
        s.append(T(x + 14, 58, d, "sm mu"))
    s.append(f'<line x1="282" y1="40" x2="316" y2="40" class="fgline" style="stroke-width:2" marker-end="url(#ar-gray)"/>')
    s.append(f'<line x1="604" y1="40" x2="636" y2="40" class="fgline" style="stroke-width:2" '
             f'marker-start="url(#ar-gray)" marker-end="url(#ar-gray)"/>')
    s.append(T(299, 94, "ノートの落下", "sm mu", "middle"))
    s.append(T(620, 94, "キラ事件", "sm mu", "middle"))
    s.append(T(20, 128, "ノートの掟（世界の法則）", "h"))
    s.append(T(560, 128, "掟が生む出来事", "h"))
    rules = ["名前を書くと死ぬ（顔を知る必要）", "死因なしなら40秒後に心臓麻痺", "死の状況・行動を一定範囲で操れる",
             "切れ端に書いても有効", "ノートに触れると死神が見える", "目の取引：寿命半分で名前が見える",
             "所有権放棄で記憶を失い、触れて戻る", "死神は人を救うため殺すと死ぬ",
             "【偽】13日書かなければ持ち主は死ぬ", "【偽】燃やせば触れた全員が死ぬ"]
    events = [("犯罪者の心臓麻痺が続発", [0, 1]), ("テイラー中継で関東と判明", [0]), ("FBI捜査官12人を一斉殺害", [2, 3]),
              ("ナオミを自殺させる", [2]), ("ミサが目で月を特定", [5]), ("捜査本部がレムを目撃", [4]),
              ("監禁と記憶喪失の作戦", [6]), ("火口逮捕で月が記憶回復", [6, 4]), ("腕時計の切れ端で火口殺害", [3]),
              ("月とミサの嫌疑が晴れる", [8]), ("Lがノートを焼けない", [9]), ("レムがLを殺し消滅", [7])]

    def ry(i):
        return 142 + i * 44

    def ey(j):
        return 142 + j * 40

    links = []
    for j, (_, rs) in enumerate(events):
        for i in rs:
            fake = i >= 8
            col = RED if fake else BLUE
            y1, y2 = ry(i) + 18, ey(j) + 16
            st = f"stroke:{col};stroke-width:1.8;fill:none;opacity:.75" + (";stroke-dasharray:6 4" if fake else "")
            links.append(f'<path d="M380,{y1} C470,{y1} 470,{y2} 560,{y2}" style="{st}"/>')
    s.extend(links)
    for i, r in enumerate(rules):
        fake = i >= 8
        st = f' style="stroke:{RED};stroke-width:1.5;stroke-dasharray:5 3"' if fake else ""
        s.append(f'<rect x="20" y="{ry(i)}" width="360" height="36" rx="6" class="card"{st}/>')
        s.append(T(32, ry(i) + 24, r, "sm"))
    for j, (e, _) in enumerate(events):
        s.append(f'<rect x="560" y="{ey(j)}" width="350" height="32" rx="6" class="card"/>')
        s.append(T(572, ey(j) + 22, e, "sm"))
    legend = (sw(BLUE, "作中の掟が出来事を可能にする") + sw(RED, "偽の掟（月がリュークに書かせた）", "dashed")
              + '<div class="caveat">UI案4：世界の法則と依存グラフ。上段は世界の層と勢力、下段は掟カードと、その掟がなければ成立しない出来事の対応。掟を変えたとき崩れるプロットが辿れる。偽の掟は「作中で真と信じられている設定」として別の色で扱う。</div>')
    page("04-world-rules.html", "UI案4　世界の構造と法則（掟→出来事の依存グラフ）",
         "設定を飾りではなく制約として扱う。各掟から、それを使って成立する出来事へ線を引く。",
         920, 625, "".join(s), legend)


# ---------------------------------------------------------------- 5. テーマ・シンボル
def fig5():
    s = [T(135, 24, "テーマ", "h", "middle"), T(470, 24, "シンボル・隠喩", "h", "middle"), T(800, 24, "具体的な場面", "h", "middle")]
    themes = [("正義の相克", "キラの正義 対 Lの正義", BLUE), ("神を名乗る傲慢", "力が人を変える", RED),
              ("頭脳戦という遊戯", "対局としての捜査", AMBER), ("退屈", "死神と月の共通の出発点", TEAL),
              ("献身と利用", "愛の非対称", PINK)]
    symbols = [("リンゴ", "誘惑・禁断の果実（解釈）"), ("デスノート", "裁きの権能"), ("「新世界の神」", "月の自己像という隠喩"),
               ("テニス・対局", "互いの手を読む頭脳戦"), ("手錠", "宿敵であり友である拘束"), ("名前「月」と「L」", "光と影の対（解釈）"),
               ("レムの灰", "自己犠牲の帰結"), ("死神界の荒廃", "退屈の象徴")]
    scenes = ["第1話：ノートを拾う", "リンゴと引換えのカメラ探し", "「新世界の神になる」宣言", "入学式「私はL」とテニス",
              "手錠でつながる共同捜査", "記憶回復と「計画通り」", "レムがLを殺し灰になる"]

    def ty(i):
        return 40 + i * 92

    def sy(i):
        return 40 + i * 58

    def cy(i):
        return 46 + i * 66

    ts = [(0, 1, 1), (0, 5, 0), (1, 1, 1), (1, 2, 1), (1, 0, 0), (2, 3, 1), (2, 4, 1), (2, 5, 0), (3, 7, 1), (3, 0, 0),
          (4, 6, 1), (4, 4, 0)]
    sc = [(0, 1, 1), (0, 0, 1), (1, 0, 1), (2, 2, 1), (2, 5, 1), (3, 3, 1), (4, 4, 1), (5, 3, 0), (6, 6, 1), (7, 0, 1)]
    for t, y, solid in ts:
        col = themes[t][2]
        y1, y2 = ty(t) + 28, sy(y) + 25
        st = f"stroke:{col};stroke-width:2;fill:none;opacity:.8" + ("" if solid else ";stroke-dasharray:6 4")
        s.append(f'<path d="M250,{y1} C292,{y1} 292,{y2} 335,{y2}" style="{st}"/>')
    for y, c, solid in sc:
        y1, y2 = sy(y) + 25, cy(c) + 20
        st = f"stroke:{GRAY};stroke-width:1.8;fill:none" + ("" if solid else ";stroke-dasharray:6 4")
        s.append(f'<path d="M605,{y1} C648,{y1} 648,{y2} 690,{y2}" style="{st}"/>')
    for i, (n, g, col) in enumerate(themes):
        s.append(f'<rect x="20" y="{ty(i)}" width="230" height="56" rx="6" class="card"/>')
        s.append(f'<rect x="20" y="{ty(i)}" width="5" height="56" style="fill:{col}"/>')
        s.append(T(34, ty(i) + 23, n, "b"))
        s.append(T(34, ty(i) + 45, g, "sm mu"))
    for i, (n, g) in enumerate(symbols):
        s.append(f'<rect x="335" y="{sy(i)}" width="270" height="50" rx="6" class="card"/>')
        s.append(T(347, sy(i) + 21, n, "b sm"))
        s.append(T(347, sy(i) + 41, g, "sm mu"))
    for i, n in enumerate(scenes):
        s.append(f'<rect x="690" y="{cy(i)}" width="220" height="40" rx="6" class="card"/>')
        s.append(T(702, cy(i) + 26, n, "sm"))
    legend = (sw(GRAY, "作中で示される結びつき") + sw(GRAY, "解釈（作中で明言されない）", "dashed")
              + "　テーマから出る線の色はテーマごと"
              + '<div class="caveat">UI案5：テーマ・シンボル・場面の三段マップ。抽象（テーマ）から具体（場面）へ線を辿り、どのテーマが場面で一度も具体化されていないか、どのシンボルが孤立しているかを見つける。シンボルの意味づけの一部は解釈で、点線で区別する。</div>')
    page("05-themes-symbols.html", "UI案5　テーマ・シンボル・隠喩の構造（三段マップ）",
         "テーマを、それを運ぶシンボルや隠喩、さらに具体的な場面へ結ぶ。解釈による結びつきは点線にして事実と分ける。",
         920, 510, "".join(s), legend)


if __name__ == "__main__":
    for f in (fig1, fig2, fig3, fig4, fig5):
        f()
    print("\n".join(sorted(p.name for p in OUT.glob("*.html"))))
