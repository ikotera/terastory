#!/usr/bin/env python3
"""S0 の候補（Tauri・GPUI）の計測（docs/s0/procedure.md）。

使い方（リポジトリの直下で）:
  python3 -I scripts/s0/measure.py --bin <ビルドした実行ファイル> --name <App 名> --data <スクラッチの作品フォルダ> \
      --render svg --runs 3 --auto scroll,drag,popup --out <スクラッチ>/result.json

1 回の手順（合成のキー・マウスイベントは送らない。操作はアプリの中のタイマー）:
  0. 画面ロック（CGSSessionScreenIsLocked）・最後の操作からの秒数（HIDIdleTime）・負荷・build-queue を記録する
  1. 実行ファイルをスクラッチの .app に包み、起動直前の時刻を TERASTORY_MEASURE で渡して `open -n -g -F` で起動する
     （LaunchServices 経由。前面に出さない。WebKit の子プロセスを responsibility でアプリに結び付けるため）。
     窓は利用者の入力を奪わず（focus なし）、他の窓に隠れて描画が止まらないよう手前に浮かせる（TERASTORY_ON_TOP=1）。
     App Nap は -NSAppSleepDisabled YES で止める
  2. 最初の描画の行（first_paint）を待つ → 3 秒待ってメモリ（phys_footprint。本体＋WebKit の子プロセス）
  3. 10 秒間の CPU 時間の増分（無操作。本体＋WebKit の子プロセス）
  4. --auto があれば、アプリの中の自動の操作（縦・横のスクロール、行・列のドラッグ、ポップアップ 20 回）の間の CPU、
     終わった後のメモリ
  5. アプリが自分で終わるのを待ち（TERASTORY_QUIT_AFTER_AUTO）、残っていれば SIGTERM。WebKit の子プロセスが消えたことを確かめる
"""
import argparse
import ctypes
import json
import os
import plistlib
import re
import shutil
import signal
import statistics
import struct
import subprocess
import time
from pathlib import Path

_lib = ctypes.CDLL("/usr/lib/libSystem.B.dylib")
_resp = _lib.responsibility_get_pid_responsible_for_pid
_resp.restype = ctypes.c_int
_resp.argtypes = [ctypes.c_int]
HOME = str(Path.home())


def tilde(s: str) -> str:
    return s.replace(HOME, "~")


def webkit_children(app_pid: int) -> dict:
    out = subprocess.run(["ps", "-axo", "pid=,comm="], capture_output=True, text=True).stdout
    res = {}
    for line in out.splitlines():
        parts = line.strip().split(None, 1)
        if len(parts) != 2 or "com.apple.WebKit" not in parts[1]:
            continue
        pid = int(parts[0])
        if _resp(pid) == app_pid:
            res[pid] = parts[1].rsplit("/", 1)[-1].replace("com.apple.WebKit.", "")
    return res


def footprint(pid: int):
    """phys_footprint（MB）を proc_pid_rusage（RUSAGE_INFO_V4）で読む（`footprint` コマンドと同じ値）"""
    buf = ctypes.create_string_buffer(512)
    if _lib.proc_pid_rusage(ctypes.c_int(pid), ctypes.c_int(4), buf) != 0:
        return None
    phys = struct.unpack_from("<16x8Q", buf.raw)[7]
    return round(phys / 1024 / 1024, 1)


def cpu_seconds(pid: int):
    out = subprocess.run(["ps", "-o", "time=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
    if not out:
        return None
    secs = 0.0
    for p in out.replace("-", ":").split(":"):
        secs = secs * 60 + float(p)
    return secs


def mem_snapshot(app_pid: int) -> dict:
    procs = {app_pid: "app"}
    procs.update(webkit_children(app_pid))
    snap = {f"{name}": footprint(pid) for pid, name in procs.items()}
    snap["total"] = round(sum(v or 0 for v in snap.values()), 1)
    return snap


def cpu_snap(pids) -> dict:
    return {p: cpu_seconds(p) for p in pids}


def cpu_delta(a: dict, b: dict) -> float:
    """プロセスごとの増分の合計。片方で読めなかったプロセスは数えない（読めない回を 0 とみなすと累計がそのまま増分に入る）"""
    return sum(b[p] - a[p] for p in a if a.get(p) is not None and b.get(p) is not None)


def alive(pid: int) -> bool:
    return subprocess.run(["ps", "-p", str(pid)], capture_output=True).returncode == 0


def machine_state() -> dict:
    root = subprocess.run(["ioreg", "-n", "Root", "-d1", "-a"], capture_output=True).stdout
    locked = None
    try:
        d = plistlib.loads(root)
        for s in d.get("IOConsoleUsers", []):
            if "CGSSessionScreenIsLocked" in s:
                locked = bool(s["CGSSessionScreenIsLocked"])
        if locked is None:
            locked = False
    except Exception:  # noqa: BLE001
        pass
    hid = subprocess.run(["ioreg", "-c", "IOHIDSystem"], capture_output=True, text=True).stdout
    m = re.search(r'"HIDIdleTime" = (\d+)', hid)
    idle = round(int(m.group(1)) / 1e9, 1) if m else None
    load = subprocess.run(["uptime"], capture_output=True, text=True).stdout.strip().split("load averages:")[-1].strip()
    bq = subprocess.run(["build-queue", "status"], capture_output=True).stdout.decode("utf-8", "replace").strip().splitlines()
    return {"screen_locked": locked, "hid_idle_s": idle, "load": load, "build_queue": bq[:2]}


def window_shot(pid: int, out: Path) -> str:
    """画面に出ている窓だけを撮る（screencapture -l）。窓の番号は scripts/s0/winid.swift で探す"""
    exe = out.parent / "winid"
    if not exe.exists():
        subprocess.run(["swiftc", "-O", str(Path(__file__).with_name("winid.swift")), "-o", str(exe)], capture_output=True)
    rows = subprocess.run([str(exe), str(pid)], capture_output=True, text=True).stdout.splitlines()
    wins = []
    for r in rows:
        p = r.split()
        if len(p) >= 4 and p[3] == "onscreen=true":
            w, h = (int(v) for v in p[1].split("x"))
            wins.append((w * h, p[0]))
    if not wins:
        return "no window"
    wid = max(wins)[1]
    res = subprocess.run(["screencapture", "-x", "-o", "-l", wid, str(out)], capture_output=True, text=True)
    return "ok" if res.returncode == 0 else res.stderr.strip()


def make_app(binary: Path, name: str, root: Path) -> Path:
    app = root / f"{name}.app"
    if app.exists():
        shutil.rmtree(app)
    (app / "Contents/MacOS").mkdir(parents=True)
    shutil.copy2(binary, app / "Contents/MacOS" / name)
    info = {
        "CFBundleExecutable": name,
        "CFBundleIdentifier": f"com.ikotera.terastory.{name.lower()}",
        "CFBundleName": name,
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": "0.0.0",
        "NSHighResolutionCapable": True,
        "LSMinimumSystemVersion": "13.0",
    }
    with open(app / "Contents/Info.plist", "wb") as f:
        plistlib.dump(info, f)
    subprocess.run(["codesign", "--force", "--sign", "-", str(app)], capture_output=True)
    return app


def run_once(app: Path, name: str, a, logdir: Path, tag: str) -> dict:
    binary = str(app / "Contents/MacOS" / name)
    errf = logdir / f"{tag}.stderr.log"
    errf.write_text("")
    before = set(int(x) for x in subprocess.run(["pgrep", "-f", binary], capture_output=True, text=True).stdout.split())
    envs = {
        "TERASTORY_S0_DATA": a.data,
        "TERASTORY_RENDER": a.render,
        "TERASTORY_ON_TOP": "1",
        "TERASTORY_WIN_W": "1400",
        "TERASTORY_WIN_H": "900",
        "TERASTORY_AUTO": a.auto,
        "TERASTORY_AUTO_DELAY_MS": "15000",
        "TERASTORY_QUIT_AFTER_AUTO": "1",
        "TERASTORY_QUIT_SECS": str(a.quit_secs),
    }
    if a.snapshot:
        envs["TERASTORY_SNAPSHOT"] = str(logdir / f"{tag}.png")
    if a.edges:
        envs["TERASTORY_EDGES"] = a.edges
    if a.start_row is not None:
        envs["TERASTORY_START_ROW"] = str(a.start_row)
        if a.open_popup:
            envs["TERASTORY_OPEN_POPUP"] = "1"
    rec: dict = {"state_before": machine_state()}
    envs["TERASTORY_MEASURE"] = f"{time.time() * 1000:.1f}"
    cmd = ["open", "-n", "-g", "-F", "--stderr", str(errf)]
    for k, v in envs.items():
        cmd += ["--env", f"{k}={v}"]
    subprocess.run(cmd + [str(app), "--args", "-NSAppSleepDisabled", "YES"], check=True)
    pid = None
    t = time.time()
    while time.time() - t < 30 and pid is None:
        cand = [int(x) for x in subprocess.run(["pgrep", "-f", binary], capture_output=True, text=True).stdout.split()
                if int(x) not in before]
        pid = max(cand) if cand else None
        time.sleep(0.05)
    if pid is None:
        rec["error"] = "no pid"
        return rec

    def lines():
        return errf.read_text(errors="ignore").splitlines()

    def wait_for(pat: str, timeout: float) -> bool:
        t = time.time()
        while time.time() - t < timeout:
            if any(pat in l for l in lines()):
                return True
            if not alive(pid):
                return False
            time.sleep(0.1)
        return False

    kids = {}
    try:
        if not wait_for("first_paint", 90):
            rec["error"] = "first paint timeout"
            return rec
        time.sleep(3)
        if a.window_shot:
            rec["window_shot"] = window_shot(pid, logdir / f"{tag}-window.png")
        rec["mem_idle"] = mem_snapshot(pid)
        kids.update(webkit_children(pid))
        procs = [pid] + list(kids)
        c0 = cpu_snap(procs)
        time.sleep(10)
        rec["cpu_idle_10s"] = round(cpu_delta(c0, cpu_snap(procs)), 3)
        if a.auto and a.render != "empty":
            if wait_for("auto_start", 40):
                c0 = cpu_snap(procs)
                t0 = time.time()
                if wait_for("auto_done", 120):
                    rec["cpu_auto_s"] = round(cpu_delta(c0, cpu_snap(procs)), 3)
                    rec["auto_wall_s"] = round(time.time() - t0, 2)
                    rec["mem_after_auto"] = mem_snapshot(pid)
                    time.sleep(10)
                    rec["mem_settled_10s"] = mem_snapshot(pid)
                else:
                    rec["error"] = "auto timeout"
            else:
                rec["error"] = "auto did not start"
        if a.snapshot:
            wait_for("snapshot", 20)
        rec["state_after"] = machine_state()
    finally:
        kids.update(webkit_children(pid))
        t = time.time()
        while alive(pid) and time.time() - t < (10 if a.auto else 0.5):
            time.sleep(0.2)
        if alive(pid):
            os.kill(pid, signal.SIGTERM)
        t = time.time()
        while alive(pid) and time.time() - t < 10:
            time.sleep(0.1)
        if alive(pid):
            os.kill(pid, signal.SIGKILL)
        time.sleep(2)
        rec["webkit_left_after_exit"] = [k for k in kids if alive(k)]
        rec["app_alive_after_exit"] = alive(pid)
    ls = lines()
    rec["log"] = [tilde(l) for l in ls if "TS_STAT" in l]
    for l in ls:
        m = re.search(r"first_paint .*since_launch_ms=([\d.]+)", l)
        if m:
            rec["first_paint_ms"] = float(m.group(1))
    return rec


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True)
    ap.add_argument("--name", required=True)
    ap.add_argument("--data", required=True)
    ap.add_argument("--render", default="svg")
    ap.add_argument("--runs", type=int, default=3)
    ap.add_argument("--auto", default="")
    ap.add_argument("--snapshot", action="store_true")
    ap.add_argument("--quit-secs", type=int, default=150)
    ap.add_argument("--window-shot", action="store_true")
    ap.add_argument("--edges", default="", help="GPUI の点線の描き方（path|quads|none）")
    ap.add_argument("--start-row", type=int)
    ap.add_argument("--open-popup", action="store_true")
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    out = Path(a.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    app = make_app(Path(a.bin), a.name, out.parent)
    results = []
    for run in range(a.runs):
        tag = f"{a.name}-{a.render}-{run}-{int(time.time())}"
        r = run_once(app, a.name, a, out.parent, tag)
        r.update({"run": run, "render": a.render, "name": a.name, "edges": a.edges})
        results.append(r)
        print(json.dumps({k: v for k, v in r.items() if k != "log"}, ensure_ascii=False), flush=True)
        for l in r.get("log", []):
            print("   ", l, flush=True)
        time.sleep(2)
    out.write_text(json.dumps(results, ensure_ascii=False, indent=1))
    ok = [r for r in results if "error" not in r]

    def med(xs):
        xs = [x for x in xs if x is not None]
        return statistics.median(xs) if xs else None

    summary = {
        "name": a.name,
        "render": a.render,
        "runs_ok": len(ok),
        "first_paint_ms_median": med([r.get("first_paint_ms") for r in ok]),
        "first_paint_ms_all": [r.get("first_paint_ms") for r in ok],
        "mem_idle_total_mb_median": med([r["mem_idle"]["total"] for r in ok if "mem_idle" in r]),
        "mem_idle_parts_first": ok[0].get("mem_idle") if ok else None,
        "cpu_idle_10s_median": med([r.get("cpu_idle_10s") for r in ok]),
        "cpu_auto_s_median": med([r.get("cpu_auto_s") for r in ok]),
        "mem_after_auto_mb_median": med([r["mem_after_auto"]["total"] for r in ok if "mem_after_auto" in r]),
        "mem_settled_10s_mb_median": med([r["mem_settled_10s"]["total"] for r in ok if "mem_settled_10s" in r]),
        "mem_after_auto_parts_first": ok[0].get("mem_after_auto") if ok else None,
    }
    print("SUMMARY", json.dumps(summary, ensure_ascii=False))


if __name__ == "__main__":
    main()
