# Guide for AI agents: 3D-printable models

Models are Python scripts using [build123d](https://build123d.readthedocs.io).
The script is the master version; STL, STEP and 3MF files are generated from it.
The user looks at models in OCP CAD Viewer and prints them from Bambu Studio.

## Setup

- Printer: Bambu Lab P1S, 0.4 mm standard-flow nozzle, Textured PEI plate.
  For another printer, change this line, and `PRINTER` and `PROCESS` in `tools/slice.py`.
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
| `tools/run_model.py` | runs a model, fits the camera when it is another model |

## Workflow

1. **Get real measurements.** Ask for what the fit depends on. Question
   implausible numbers (mm or cm, diameter or circumference, new or used roll).
   Never present a guess as a measurement; mark placeholders in the script.
2. **Start the viewer and watcher** as background processes, if not running.
   Skip this when `OCP_PORT` is set: you are then running inside CAD chat, which
   already has both, and models you run are shown in that window.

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

<!-- only this project -->
## IKEA SKADIS

Commonly quoted sizes, not published by IKEA and not yet confirmed on the user's
board: slots 5 x 15 mm with round ends, 40 mm apart in rows and columns, alternate
columns shifted 20 mm, board 5 mm thick. `hook()` in
`models/skadis_roll_holders.py` is made for these. Update this section after the
hook test has been tried.
<!-- end -->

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
- The viewer serves one page at a time. If a model doesn't appear, another browser
  tab may have taken over the connection.

<!-- only this project -->
## CAD chat (`app/`)

A Kirigami app with the viewer on the left and a chat with Claude Code on the
right, packaged as the Flatpak `Software.Dutch.cad-chat`. Logic is in Rust
(cxx-qt), the interface in QML. There is no C++.

| Path in `app/` | Contents |
|---|---|
| `src/workshop.rs` | QML object for the models: viewer, watcher, builds, exports |
| `src/chat.rs` | QML object for the conversation |
| `src/claude.rs` | the messages of Claude Code's `stream-json` mode |
| `src/chats.rs` | earlier chats, as JSON files in the app's data folder |
| `src/host.rs` | starts programs on the host with `flatpak-spawn` |
| `src/helper.rs` | background programs that stop with the app |
| `src/project.rs` | the project folder, models, exports, output of `watch.py` |
| `src/qt.rs` | Qt and KDE calls that cxx-qt-lib lacks |
| `qml/` | `Main.qml`, `ChatView.qml` and `RequestCard.qml` (permissions, questions) |
| `Software.Dutch.cad-chat.*` | manifest, menu entry, app details and icon |

- Install or update: `app/install.sh`. Check: `app/check.sh` (rustfmt, clippy and
  tests in the Flatpak SDK). `app/check.sh <arguments>` runs cargo there, for
  example `app/check.sh update`. Don't install packages on the host.
- Releases: a tag `v<version>` that matches `app/Cargo.toml` and the metainfo file makes
  GitHub Actions build a release, which the user's Flatpak server then offers to their PCs. Only tag when asked.
- New projects get `watch.py`, `tools/`, the Python files and this guide from here: see
  the manifest. Parts between `only this project` and `end` comments are left out.
- Builds go to `~/.cache/cadchat-flatpak`, not to `app/target`: cargo hangs when it
  finds the builder's folders there.
- Claude Code, the project's Python and Bambu Studio run on the host. Start them
  through `host::command`: its `--watch-bus` stops them when the app ends, also
  after a crash. Host process IDs mean nothing inside the sandbox.
- The sandbox can only read the home folder. Share files with the host in
  `host::shared_folder()`.
- Every message to Claude starts with a `<cad-chat>` block (`describeWindow` in
  `Main.qml`): the open model, the status, the log if a build failed, and a picture of
  the 3D view in `host::shared_folder()`. The user doesn't see this block.
- Claude opens another model in the viewer with `touch models/<name>.py`; the watcher
  does the rest. That command is allowed without asking.
- The model picker lists what Claude Code answers to an `initialize` request, without
  the older versions, and switches with `set_model`. Don't hard-code model names.
- The Claude Code message format has no published guarantee. Unknown messages are
  ignored; if the chat breaks after an update, start with `claude.rs` and its tests.
- Every window starts its own viewer on a free port and sets `OCP_PORT`, so models,
  the watcher and the chat use that window.
- The app waits until the page has registered with the viewer (an `L:` message)
  before it sends the first model. Don't replace this with a fixed delay.
- Keep `layer.enabled` on the WebEngineView. Without it, the view turns black when
  the page is idle and the chat changes (seen with Qt 6.11).
- Debug output: `flatpak run --env=CADCHAT_DEBUG=1 --env=QT_FORCE_STDERR_LOGGING=1
  Software.Dutch.cad-chat`. `--ask "text"` sends a message at the start.
- Test without disturbing the desktop: run `kwin_wayland --virtual --socket <name>`
  in `dbus-run-session` with its own `XDG_RUNTIME_DIR`, start the app with
  `WAYLAND_DISPLAY` set to that socket's full path, and take pictures with
  `spectacle -b -n -f -o <file>` inside that session
  (`KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1`). Buttons can be pressed through AT-SPI
  when the app has `QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1`, but that also reaches the
  user's own CAD chat window: make sure it is closed first. `--ask` needs no AT-SPI.
<!-- end -->
