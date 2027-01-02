"""Opens the app many times on Linux and says how long it takes to show its window.

    cargo build --release && python3 tools/measure_opening.py

It needs Xvfb and xdotool. The window appears with its first picture already drawn.
On Windows, `installer/measure.ps1` does the same.
"""

import os
import statistics
import subprocess
import tempfile
import time
from pathlib import Path

APP = Path(__file__).resolve().parents[1] / "target/release/yuragi"
SCREEN = ":77"
TIMES = 30
NARROWEST = 700


def output(env, *order):
    return subprocess.run(order, env=env, capture_output=True, text=True).stdout


def has_window(env):
    for window in output(env, "xdotool", "search", "--onlyvisible", "--name", "^Yuragi").split():
        for line in output(env, "xdotool", "getwindowgeometry", "--shell", window).splitlines():
            if line.startswith("WIDTH=") and int(line[6:]) >= NARROWEST:
                return True
    return False


def open_app(env):
    start = time.perf_counter()
    app = subprocess.Popen([APP], env=env)
    while not has_window(env):
        if app.poll() is not None or time.perf_counter() - start > 30:
            raise SystemExit("the app shows no window")
        time.sleep(0.002)
    return app, (time.perf_counter() - start) * 1000


def processor_time(app):
    fields = Path(f"/proc/{app.pid}/stat").read_text().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


def measure(env):
    times = []
    for _ in range(TIMES + 1):
        app, took = open_app(env)
        time.sleep(0.8)
        app.kill()
        app.wait()
        times.append(took)
    app, _ = open_app(env)
    time.sleep(20)
    before = processor_time(app)
    time.sleep(10)
    busy = (processor_time(app) - before) * 10
    status = Path(f"/proc/{app.pid}/status").read_text().splitlines()
    memory = next(int(line.split()[1]) for line in status if line.startswith("VmRSS"))
    app.kill()
    app.wait()
    print("| What | How much |\n|---|---:|")
    print(f"| Opens, the first time | {times[0]:.0f} ms |")
    print(f"| Opens, the next times | {statistics.median(times[1:]):.0f} ms |")
    print(f"| The slowest of them | {max(times[1:]):.0f} ms |")
    print(f"| Memory | {memory / 1024:.0f} MB |")
    print(f"| Processor while nothing moves | {busy:.1f} % |")
    print(f"| The app on the disk | {APP.stat().st_size / 1024 / 1024:.0f} MB |")


with tempfile.TemporaryDirectory() as home:
    # A home of its own, as somebody who opens it for the first time.
    env = dict(os.environ, DISPLAY=SCREEN, HOME=home, XDG_RUNTIME_DIR=home)
    env.pop("WAYLAND_DISPLAY", None)
    order = ["Xvfb", SCREEN, "-screen", "0", "1400x900x24", "-noreset"]
    screen = subprocess.Popen(order, stderr=subprocess.DEVNULL)
    try:
        time.sleep(2)
        measure(env)
    finally:
        screen.kill()
        screen.wait()
