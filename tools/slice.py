"""Slice an STL with the installed Bambu Studio flatpak. Never starts a print.

    uv run python tools/slice.py exports/part.stl [--filament "Bambu PETG HF"]
        [--set wall_loops=5 --set sparse_infill_density=25%]

Writes exports/sliced/<part>.gcode.3mf and reports time and filament. Settings:
P1S, 0.4 mm nozzle, 0.20 mm Standard, Textured PEI, no supports.
"""

import argparse
import json
import subprocess
import tempfile
from pathlib import Path

APP = "com.bambulab.BambuStudio"
PRINTER = "Bambu Lab P1S 0.4 nozzle"
PROCESS = "0.20mm Standard @BBL X1C"    # Bambu uses the X1C profile for the P1S
PLATE = "Textured PEI Plate"
OUT = Path(__file__).resolve().parent.parent / "exports" / "sliced"
NOT_INCLUDED = {"name", "inherits", "include", "type", "from", "instantiation", "setting_id"}


def load(root, kind, name):
    """Load a profile with everything it inherits; the CLI does not do this."""
    data = json.loads((root / kind / f"{name}.json").read_text())
    merged = load(root, kind, data["inherits"]) if data.get("inherits") else {}
    for include in data.get("include") or []:
        extra = load(root, kind, include)
        merged.update({k: v for k, v in extra.items() if k not in NOT_INCLUDED})
    merged.update(data)
    return merged


def find_filament(root, wanted):
    """Find the profile of a filament that is meant for this printer."""
    for path in sorted((root / "filament").glob(f"{wanted} @*.json")):
        data = load(root, "filament", path.stem)
        if data.get("instantiation") == "true" and PRINTER in data.get("compatible_printers", []):
            return path.stem, data
    raise SystemExit(f"No '{wanted}' profile for {PRINTER}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("stl", type=Path)
    parser.add_argument("--filament", default="Bambu PLA Basic")
    parser.add_argument("--set", action="append", default=[], metavar="KEY=VALUE")
    args = parser.parse_args()
    stl = args.stl.resolve(strict=True)

    location = subprocess.run(["flatpak", "info", "--show-location", APP],
                              capture_output=True, text=True, check=True).stdout.strip()
    root = Path(location) / "files/share/BambuStudio/profiles/BBL"
    filament_name, filament = find_filament(root, args.filament)
    process = load(root, "process", PROCESS)
    process["curr_bed_type"] = PLATE
    for item in args.set:
        key, value = item.split("=", 1)
        if key not in process:
            raise SystemExit(f"Unknown process setting: {key}")
        process[key] = value

    with tempfile.TemporaryDirectory() as tmp:
        for name, data in (("machine", load(root, "machine", PRINTER)),
                           ("process", process), ("filament", filament)):
            data = {k: v for k, v in data.items() if k not in ("inherits", "include")}
            Path(tmp, f"{name}.json").write_text(json.dumps(data | {"from": "system"}))
        run = subprocess.run(
            ["flatpak", "run", f"--filesystem={tmp}", f"--filesystem={stl.parent}:ro", APP,
             "--debug", "1", "--load-settings", f"{tmp}/machine.json;{tmp}/process.json",
             "--load-filaments", f"{tmp}/filament.json", "--curr-bed-type", PLATE,
             "--arrange", "1", "--orient", "0", "--slice", "0", "--outputdir", tmp,
             "--export-3mf", "out.gcode.3mf", str(stl)], capture_output=True, text=True)
        result_file, sliced = Path(tmp, "result.json"), Path(tmp, "out.gcode.3mf")
        result = json.loads(result_file.read_text()) if result_file.exists() else {}
        if run.returncode or result.get("return_code") != 0 or not sliced.exists():
            raise SystemExit(f"Slicing failed: {result.get('error_string')}\n"
                             f"{run.stdout[-1500:]}{run.stderr[-1500:]}")
        OUT.mkdir(parents=True, exist_ok=True)
        target = OUT / f"{stl.stem}.gcode.3mf"
        target.write_bytes(sliced.read_bytes())

    plate = result["sliced_plates"][0]
    grams = sum(f["total_used_g"] for f in plate["filaments"])
    print(f"{target}\n{filament_name}: {grams:.1f} g, "
          f"{plate['total_predication'] / 60:.0f} min {plate['warning_message']}".rstrip())
