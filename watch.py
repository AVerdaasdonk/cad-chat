"""Re-run a model script whenever it is saved, which updates the viewer.

Files in models/ whose names start with "_" are ignored.
"""

import subprocess
import sys
import time
from pathlib import Path

MODELS = Path(__file__).resolve().parent / "models"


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
    seen = scan()
    print(f"Watching {MODELS} (Ctrl+C to stop)", flush=True)
    while True:
        time.sleep(0.5)
        current = scan()
        for path, mtime in current.items():
            if seen.get(path) != mtime:
                print(f"\n[{time.strftime('%H:%M:%S')}] {path.name}", flush=True)
                code = subprocess.run([sys.executable, str(path)]).returncode
                print("OK" if code == 0 else f"FAILED (exit {code})", flush=True)
        seen = current


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
