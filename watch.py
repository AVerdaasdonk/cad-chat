"""Re-run a model script whenever it is saved, which updates the viewer.

Files in models/ whose names start with "_" are ignored.
"""

import os
import socket
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent
MODELS = ROOT / "models"


def scan():
    found = {}
    for path in MODELS.glob("*.py"):
        if path.name.startswith("_"):
            continue
        try:
            found[path] = path.stat().st_mtime_ns
        except FileNotFoundError:  # replaced by an editor during the scan
            pass
    return found


def main():
    # Only one watcher per viewer, otherwise every save builds twice. The name is
    # an abstract socket: it is not a file and disappears with the process.
    lock = socket.socket(socket.AF_UNIX)
    try:
        lock.bind(f"\0cad-watch:{ROOT}:{os.environ.get('OCP_PORT', '3939')}")
    except OSError:
        print("Another watcher is already running for this viewer", flush=True)
        return
    seen = scan()
    print(f"Watching {MODELS} (Ctrl+C to stop)", flush=True)
    while True:
        time.sleep(0.5)
        current = scan()
        for path, mtime in current.items():
            if seen.get(path) != mtime:
                print(f"\n[{time.strftime('%H:%M:%S')}] {path.name}", flush=True)
                code = subprocess.run([sys.executable, str(ROOT / "tools/run_model.py"),
                                       str(path)]).returncode
                print("OK" if code == 0 else f"FAILED (exit {code})", flush=True)
        seen = current


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
