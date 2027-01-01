# Guide for AI agents: 3D-printable models

Models are Python scripts using [build123d](https://build123d.readthedocs.io).
The script is the master version; STL, STEP and 3MF files are generated from it.
The user looks at models in OCP CAD Viewer and prints them from Bambu Studio.

## Setup

- Printer: Bambu Lab P1S, 0.4 mm standard-flow nozzle, Textured PEI plate.
- Bambu Studio is the flatpak `com.bambulab.BambuStudio`.
- Python runs through `uv` with Python 3.12 (`.python-version`). The system
  Python may be too new for the CAD libraries. Use `uv run ...` and `uv add ...`.
- The viewer package is `ocp-viewer` (`from ocp_viewer import show`), not
  `ocp-vscode`.

| Path | Contents |
|---|---|
| `models/` | one script per design, parameters at the top |
| `exports/` | generated STL and STEP files, may also hold the user's own 3MF projects |
| `exports/sliced/` | output of `tools/slice.py` |
| `watch.py` | re-runs a model when it is saved |
| `tools/check_stl.py` | size, plate contact, overhangs, preview picture |
| `tools/slice.py` | slices an STL, reports grams and minutes |

## Workflow

1. **Get real measurements.** Ask for what the fit depends on. Question
   implausible numbers (mm or cm, diameter or circumference, new or used roll).
   Never present a guess as a measurement; mark placeholders in the script.
2. **Start the viewer and watcher** as background processes, if not running:

       uv run python -m ocp_viewer --host 127.0.0.1
       uv run python -u watch.py

   The user opens http://127.0.0.1:3939/viewer. The page only shows models sent
   while it is open. If it was opened late, run the model script again.
3. **Write the model** in `models/<name>.py` (see conventions below). Saving it
   triggers the watcher, so don't also run it by hand at the same time.
4. **Check it**, and look at the picture yourself:

       uv run python tools/check_stl.py exports/<part>.stl --png /tmp/preview.png

   Also check in build123d, with a throwaway script outside the project: one
   valid solid per part, no overlap between mating parts (`a & b`), no overlap
   with a dummy of the real object, and moving parts tested in several positions.
5. **Print a small fit test first** when a part has to fit something real.
6. **Slice** to get real weights and times:

       uv run python tools/slice.py exports/<part>.stl --filament "Bambu PETG HF" \
           --set wall_loops=5 --set sparse_infill_density=25%

7. **The user starts the print.** Hand over the STL, filament and settings. Say
   what was only checked digitally and what has really been printed.

## Model conventions

- Millimetres. Named parameters at the top, with a comment on what to change if
  the fit is wrong.
- Keep geometry importable; put exports and `show(...)` under
  `if __name__ == "__main__":`.
- Export in print position: flat side on Z=0, no supports needed.
- Name left and right as seen by the user from the front, and check it.

## Design rules

- Build volume is 256 x 256 x 256 mm; stay under about 245 mm tall. Split longer
  parts and join them with a glued sleeve.
- Layers are the weak direction. Let loads run along them: hooks print on their side.
- Overhangs up to 45 degrees print without supports. Use diamond openings and
  stepped or chamfered undersides.
- Walls of 1.6 mm are the practical minimum for these parts. Thin walls print
  solid, so infill hardly changes the weight; change the geometry instead.
- Clearances used so far: 0.15 mm per side for a glued sleeve, 0.15 mm radial for
  a clip hinge, 0.4 mm on the diameter for a clip on a tube. Only the tube clip
  has been confirmed on a real print.
- Tall parts with little plate contact need an 8 mm outer brim.
- PLA for indoors. PETG for load, heat or outdoors.

## IKEA SKADIS

Commonly quoted sizes, not published by IKEA and not yet confirmed on the user's
board: slots 5 x 15 mm with round ends, 40 mm apart in rows and columns, alternate
columns shifted 20 mm, board 5 mm thick. `hook()` in
`models/skadis_roll_holders.py` is made for these. Update this section after the
hook test has been tried.

## Pitfalls

- **Never start a print or change printer settings** without the user's explicit
  request. Direct control would need LAN Only mode plus Developer Mode, which
  disconnects the printer from Bambu's cloud.
- Don't overwrite or delete 3MF files you did not create. Never commit 3MF files:
  they can contain the user's Bambu Lab user ID (`.gitignore` excludes them).
- Rebuilding replaces STLs under the same name. Tell the user to import them again.
- The Bambu Studio command line doesn't resolve inherited profiles;
  `tools/slice.py` merges them first. OpenGL errors in its output only mean that
  there is no thumbnail.
- After `--set`, the Bambu Studio panel may still show the preset's own values,
  while the sliced file has the right ones. Slicing again there loses the
  changes, so have the user enter them in the panel too.
- "High Flow" in Bambu Studio is a nozzle type, not a filament setting.

## Idea: KDE app with viewer and chat

Not started and nothing decided. Goal: one window with the model next to an AI chat.

- The viewer is a local web page, so a Qt WebEngine view can show it.
- The chat could be an embedded terminal running `claude` in this folder
  (simplest), or an own chat panel on top of the Claude Agent SDK.
- The app would start and stop the viewer and `watch.py`, and re-run the current
  model once the page has loaded, because the viewer doesn't show earlier models.
