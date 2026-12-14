#!/usr/bin/env python3
"""S0 の計測結果（scripts/s0/measure.py の JSON）を Markdown の表にまとめる。

使い方: python3 -I scripts/s0/summarize.py <結果の JSON>...
"""
import json
import re
import statistics
import sys
from pathlib import Path


def med(xs):
    xs = [x for x in xs if x is not None]
    return statistics.median(xs) if xs else None


def stat_lines(r, kind, what):
    for l in r.get("log", []):
        if f"TS_STAT {kind} " in l and f"what={what} " in l:
            return l
    return None


def field(line, key):
    if not line:
        return None
    m = re.search(rf"{key}=([\d.]+)", line)
    return float(m.group(1)) if m else None


def fmt(v, nd=1):
    return "―" if v is None else f"{v:.{nd}f}"


def main():
    rows = []
    for p in sys.argv[1:]:
        data = json.loads(Path(p).read_text())
        ok = [r for r in data if "error" not in r]
        label = f"{data[0]['name'].replace('TerastoryS0', '')} {data[0]['render']}{(' ' + data[0]['edges']) if data[0].get('edges') else ''}"
        row = {
            "label": label,
            "runs": f"{len(ok)}/{len(data)}",
            "first_paint": med([r.get("first_paint_ms") for r in ok]),
            "first_paint_all": [r.get("first_paint_ms") for r in ok],
            "mem_idle": med([r["mem_idle"]["total"] for r in ok if "mem_idle" in r]),
            "mem_parts": ok[0]["mem_idle"] if ok else {},
            "cpu_idle": med([r.get("cpu_idle_10s") for r in ok]),
            "mem_after": med([r["mem_after_auto"]["total"] for r in ok if "mem_after_auto" in r]),
            "mem_settled": med([r["mem_settled_10s"]["total"] for r in ok if "mem_settled_10s" in r]),
            "mem_after_parts": ok[0].get("mem_after_auto", {}) if ok else {},
            "cpu_auto": med([r.get("cpu_auto_s") for r in ok]),
            "loads": [r["state_before"]["load"].split()[0] for r in data],
            "hid": [r["state_before"]["hid_idle_s"] for r in data],
            "locked": sorted({r["state_before"]["screen_locked"] for r in data}),
        }
        for what in ["scroll_v", "scroll_h", "drag_row", "drag_col"]:
            row[f"{what}_iv"] = med([field(stat_lines(r, "frames", what), "avg_ms") for r in ok])
            row[f"{what}_iv99"] = med([field(stat_lines(r, "frames", what), "p99_ms") for r in ok])
            row[f"{what}_over"] = med([field(stat_lines(r, "frames", what), "over_16_7_pct") for r in ok])
            row[f"{what}_work"] = med([field(stat_lines(r, "work", what), "avg_ms") for r in ok])
            row[f"{what}_work99"] = med([field(stat_lines(r, "work", what), "p99_ms") for r in ok])
        pop = [next((l for l in r.get("log", []) if "TS_STAT popup " in l), None) for r in ok]
        row["popup_avg"] = med([field(l, "avg_ms") for l in pop])
        row["popup_p99"] = med([field(l, "p99_ms") for l in pop])
        rt = [next((l for l in r.get("log", []) if "popup_roundtrip" in l), None) for r in ok]
        row["popup_ok"] = [re.search(r"ok=(\d+/\d+)", l).group(1) if l and "ok=" in l else None for l in rt]
        row["rt_avg"] = med([field(l, "avg_ms") for l in rt])
        dr = [next((l for l in r.get("log", []) if "drag_result" in l), None) for r in ok]
        row["drag_ok"] = all(l and "false" not in l for l in dr) if dr and ok and "auto_start" in " ".join(ok[0].get("log", [])) else None
        rows.append(row)

    print("| 候補・描き方 | 回 | 初回描画 ms（中央値） | メモリ 無操作 MB | 無操作 CPU 秒/10 秒 | 自動操作後 MB（直後／10 秒後） | 負荷（各回の開始時） |")
    print("|---|---|---|---|---|---|---|")
    for r in rows:
        print(f"| {r['label']} | {r['runs']} | {fmt(r['first_paint'], 0)} | {fmt(r['mem_idle'])} | {fmt(r['cpu_idle'], 2)} | {fmt(r['mem_after'])}／{fmt(r['mem_settled'])} | {', '.join(r['loads'])} |")
    print()
    print("| 候補・描き方 | 縦スクロール 間隔 平均/p99 ms（16.7 超 %） | 仕事 平均/p99 ms | 横スクロール 間隔／仕事 ms | 行ドラッグ 間隔／仕事 ms | 列ドラッグ 間隔／仕事 ms | ポップアップ表示 平均/p99 ms | 往復一致 | 自動操作中 CPU 秒 |")
    print("|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        if r["scroll_v_iv"] is None and r["popup_avg"] is None:
            continue
        print(
            f"| {r['label']} | {fmt(r['scroll_v_iv'])}/{fmt(r['scroll_v_iv99'])}（{fmt(r['scroll_v_over'], 0)}） | {fmt(r['scroll_v_work'], 2)}/{fmt(r['scroll_v_work99'], 1)} "
            f"| {fmt(r['scroll_h_iv'])}／{fmt(r['scroll_h_work'], 2)} | {fmt(r['drag_row_iv'])}／{fmt(r['drag_row_work'], 2)} | {fmt(r['drag_col_iv'])}／{fmt(r['drag_col_work'], 2)} "
            f"| {fmt(r['popup_avg'])}/{fmt(r['popup_p99'])} | {', '.join(x or '―' for x in r['popup_ok'])} | {fmt(r['cpu_auto'], 2)} |"
        )
    print()
    print("メモリの内訳（1 回目。MB）:")
    for r in rows:
        print(f"- {r['label']}: 無操作 {r['mem_parts']}／自動操作の直後 {r['mem_after_parts']}")
    print()
    print("各回の開始時の画面ロック・最後の操作からの秒数:")
    for r in rows:
        print(f"- {r['label']}: locked={r['locked']} hid_idle_s={r['hid']} first_paint_all={r['first_paint_all']}")


if __name__ == "__main__":
    main()
