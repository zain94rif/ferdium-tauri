#!/usr/bin/env python3
"""Benchmark Phase 0: Tauri prototype vs baseline Electron.

Protokol mengikuti PRD §14 secara terbatas: total RSS via smaps_rollup,
cold start dari spawn sampai `-- ui_ready_ms`, jumlah run dapat diatur.
"""
import argparse
import json
import math
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
import uuid

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
HERE = os.path.dirname(os.path.abspath(__file__))
TAURI_BIN = os.environ.get(
    "PHASE0_TAURI_BIN",
    os.path.join(ROOT, "experiments/phase0-isolation/target/debug/tauri_gate"),
)
ELECTRON_BIN = os.environ.get("PHASE0_ELECTRON", "/usr/lib/electron43/electron")
ELECTRON_JS = os.path.join(HERE, "electron_bench.js")


def find_root_pid(run_id, app):
    needle = f"PHASE0_RUN_ID={run_id}".encode()
    for entry in os.listdir("/proc"):
        if not entry.isdigit():
            continue
        pid = int(entry)
        try:
            exe = os.path.basename(os.readlink(f"/proc/{pid}/exe"))
            if app == "tauri":
                if exe != "tauri_gate":
                    continue
                environ = open(f"/proc/{pid}/environ", "rb").read().split(b"\0")
                if needle in environ:
                    return pid
            elif exe == "electron":
                cmdline = open(f"/proc/{pid}/cmdline", "rb").read().split(b"\0")
                args = [part.decode(errors="replace") for part in cmdline if part]
                if any(arg.endswith("electron_bench.js") for arg in args) and not any(
                    arg.startswith("--type=") for arg in args
                ):
                    return pid
        except OSError:
            continue
    return None


def children_map():
    children = {}
    for entry in os.listdir("/proc"):
        if not entry.isdigit():
            continue
        pid = int(entry)
        try:
            stat = open(f"/proc/{pid}/stat").read()
            ppid = int(stat.rsplit(")", 1)[1].split()[1])
        except (OSError, ValueError, IndexError):
            continue
        children.setdefault(ppid, []).append(pid)
    return children


def tree_pids(root):
    children = children_map()
    seen = set()
    stack = [root]
    while stack:
        pid = stack.pop()
        if pid in seen:
            continue
        seen.add(pid)
        stack.extend(children.get(pid, []))
    return sorted(seen)


def smaps(pid):
    rss = 0
    pss = 0
    try:
        with open(f"/proc/{pid}/smaps_rollup") as handle:
            for line in handle:
                if line.startswith("Rss:"):
                    rss = int(line.split()[1])
                elif line.startswith("Pss:"):
                    pss = int(line.split()[1])
    except (OSError, ValueError, IndexError):
        pass
    if rss == 0:
        try:
            with open(f"/proc/{pid}/status") as handle:
                for line in handle:
                    if line.startswith("VmRSS:"):
                        rss = int(line.split()[1])
        except (OSError, ValueError, IndexError):
            pass
    return rss, pss


def sample_rss(root):
    pids = tree_pids(root)
    per = {pid: smaps(pid) for pid in pids}
    return sum(v[0] for v in per.values()), sum(v[1] for v in per.values()), per


def run_once(app, services, settle, hold):
    run_id = uuid.uuid4().hex[:12]
    tmp_root = os.environ.get(
        "PHASE0_TMP", "/tmp/opencode" if os.path.isdir("/tmp/opencode") else tempfile.gettempdir()
    )
    tmp = tempfile.mkdtemp(prefix=f"phase0-bench-{app}-", dir=tmp_root)
    if app == "tauri":
        cmd = [
            "xvfb-run", "-a", "--server-args=-screen 0 1280x800x24",
            "env", "-u", "WAYLAND_DISPLAY", f"PHASE0_RUN_ID={run_id}",
            "GDK_BACKEND=x11", "WEBKIT_DISABLE_COMPOSITING_MODE=1",
            "PHASE0_MODE=bench", f"PHASE0_SERVICES={services}",
            f"PHASE0_HOLD_SECS={hold}", f"PHASE0_BASE={tmp}/data",
            TAURI_BIN,
        ]
    else:
        cmd = [
            "xvfb-run", "-a", "--server-args=-screen 0 1280x800x24",
            "env", "-u", "WAYLAND_DISPLAY", f"PHASE0_RUN_ID={run_id}",
            f"PHASE0_SERVICES={services}", f"PHASE0_HOLD_SECS={hold}",
            f"PHASE0_USER_DATA={tmp}/electron",
            ELECTRON_BIN, "--ozone-platform=x11", "--disable-dev-shm-usage",
            "--no-sandbox", "--disable-gpu", ELECTRON_JS,
        ]
    env = os.environ.copy()
    env.pop("PHASE0_RUN_ID", None)
    started = time.monotonic()
    proc = subprocess.Popen(
        cmd, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
        bufsize=1, env=env,
    )
    lines = []
    ready_ms = None
    loaded_ms = None
    windows_info = ""

    def reader():
        nonlocal ready_ms, loaded_ms, windows_info
        for line in proc.stdout:
            line = line.rstrip("\n")
            lines.append(line)
            if line.startswith("-- ui_ready_ms "):
                ready_ms = int(line.split()[-1])
            elif line.startswith("-- all_loaded_ms "):
                loaded_ms = int(line.split()[-1])
            elif line.startswith("-- windows "):
                windows_info = line[len("-- windows "):]

    thread = threading.Thread(target=reader, daemon=True)
    thread.start()

    all_loaded_seen = False
    deadline = started + 75
    while time.monotonic() < deadline:
        if loaded_ms is not None:
            all_loaded_seen = True
            break
        if proc.poll() is not None:
            break
        time.sleep(0.1)
    thread.join(timeout=2)

    root = find_root_pid(run_id, app)
    rss_mib = None
    pss_mib = None
    proc_count = 0
    if root is None:
        error = "root process tidak ditemukan"
    elif not all_loaded_seen:
        error = "all_loaded tidak tercetak"
    else:
        # Settle sambil memastikan proses masih hidup.
        settle_end = time.monotonic() + settle
        while time.monotonic() < settle_end and proc.poll() is None:
            time.sleep(min(0.2, max(0, settle_end - time.monotonic())))
        root = find_root_pid(run_id, app)
        if root is None or proc.poll() is not None:
            error = "proses berhenti sebelum sampling RSS"
        else:
            rss, pss, per = sample_rss(root)
            rss_mib = round(rss / 1024.0, 1)
            pss_mib = round(pss / 1024.0, 1)
            proc_count = len(per)
            error = None
    if proc.poll() is None:
        try:
            proc.wait(timeout=max(2, hold + 5))
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=5)
    shutil.rmtree(tmp, ignore_errors=True)
    return {
        "app": app,
        "services": services,
        "run_id": run_id,
        "ui_ready_ms": ready_ms,
        "all_loaded_ms": loaded_ms,
        "rss_mib": rss_mib,
        "pss_mib": pss_mib,
        "processes": proc_count,
        "windows": windows_info,
        "error": error,
        "log_tail": lines[-8:],
    }


def pct(values, q):
    if not values:
        return None
    ordered = sorted(values)
    index = max(0, math.ceil(q * len(ordered)) - 1)
    return ordered[min(index, len(ordered) - 1)]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--runs", type=int, default=int(os.environ.get("PHASE0_RUNS", "1")))
    parser.add_argument("--settle", type=int, default=int(os.environ.get("PHASE0_SETTLE", "5")))
    parser.add_argument(
        "--scenarios",
        default=os.environ.get("PHASE0_SCENARIOS", "0,1,5"),
        help="daftar jumlah layanan dipisah koma",
    )
    parser.add_argument("--apps", default=os.environ.get("PHASE0_APPS", "tauri,electron"))
    parser.add_argument("--json", dest="json_path", default=os.environ.get("PHASE0_BENCH_JSON"))
    args = parser.parse_args()
    if not os.path.exists(TAURI_BIN):
        sys.exit(f"binary belum dibangun: {TAURI_BIN}")
    if not os.path.exists(ELECTRON_BIN):
        sys.exit(f"Electron tidak ditemukan: {ELECTRON_BIN}")

    scenarios = [int(item) for item in args.scenarios.split(",") if item.strip()]
    apps = [item.strip() for item in args.apps.split(",") if item.strip()]
    hold = args.settle + 8
    results = []
    for services in scenarios:
        for app in apps:
            for index in range(args.runs):
                result = run_once(app, services, args.settle, hold)
                result["index"] = index + 1
                results.append(result)
                print(
                    f"-- {app} services={services} run={index + 1}/{args.runs} "
                    f"ui={result['ui_ready_ms']}ms loaded={result['all_loaded_ms']}ms "
                    f"rss={result['rss_mib']}MiB pss={result['pss_mib']}MiB "
                    f"procs={result['processes']} "
                    f"windows=[{result['windows']}] error={result['error']}",
                    flush=True,
                )
                if result["error"]:
                    for line in result["log_tail"]:
                        print(f"   {line}", flush=True)

    print("\n== Ringkasan (p50 / p95) ==")
    summary = {}
    for services in scenarios:
        for app in apps:
            rows = [r for r in results if r["services"] == services and r["app"] == app]
            uis = [r["ui_ready_ms"] for r in rows if r["ui_ready_ms"] is not None]
            loads = [r["all_loaded_ms"] for r in rows if r["all_loaded_ms"] is not None]
            rss = [r["rss_mib"] for r in rows if r["rss_mib"] is not None]
            pss = [r["pss_mib"] for r in rows if r["pss_mib"] is not None]
            summary[f"{app}:{services}"] = {
                "runs": len(rows),
                "ui_ready_ms": {"p50": pct(uis, 0.50), "p95": pct(uis, 0.95)},
                "all_loaded_ms": {"p50": pct(loads, 0.50), "p95": pct(loads, 0.95)},
                "rss_mib": {"p50": pct(rss, 0.50), "p95": pct(rss, 0.95)},
                "pss_mib": {"p50": pct(pss, 0.50), "p95": pct(pss, 0.95)},
            }
            print(
                f"{app:8s} services={services}: "
                f"ui_ready p50={pct(uis, 0.50)} p95={pct(uis, 0.95)} ms | "
                f"all_loaded p50={pct(loads, 0.50)} p95={pct(loads, 0.95)} ms | "
                f"RSS p50={pct(rss, 0.50)} p95={pct(rss, 0.95)} MiB | "
                f"PSS p50={pct(pss, 0.50)} p95={pct(pss, 0.95)} MiB"
            )
    if len(apps) == 2:
        for services in scenarios:
            t = summary.get(f"tauri:{services}", {}).get("rss_mib", {}).get("p50")
            e = summary.get(f"electron:{services}", {}).get("rss_mib", {}).get("p50")
            if t and e:
                print(f"RASIO services={services}: Tauri/Electron = {100.0 * t / e:.1f}%")
    if args.json_path:
        with open(args.json_path, "w") as handle:
            json.dump({"runs": results, "summary": summary}, handle, indent=2)
        print(f"-- JSON ditulis ke {args.json_path}")
    failures = [r for r in results if r["error"]]
    if failures:
        print(f"-- {len(failures)} run gagal")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
