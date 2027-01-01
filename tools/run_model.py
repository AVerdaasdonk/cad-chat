"""Run a model script and fit the camera when it is another model than before.

    python tools/run_model.py models/part.py

While you keep working on one model, the viewer keeps its current view.
"""

import os
import runpy
import sys
import tempfile
from pathlib import Path

script = Path(sys.argv[1]).resolve()
sys.argv = [str(script)]
sys.path[0] = str(script.parent)

# Remembers the last model per viewer; gone after a reboot. CAD chat sets CAD_STATE_DIR.
state_dir = Path(os.environ.get("CAD_STATE_DIR") or os.environ.get("XDG_RUNTIME_DIR") or tempfile.gettempdir())
state = state_dir / f"cad-last-model-{os.environ.get('OCP_PORT', '3939')}"
previous = state.read_text() if state.exists() else None

if previous != str(script):
    from ocp_viewer import Camera, set_defaults

    set_defaults(reset_camera=Camera.RESET)
runpy.run_path(str(script), run_name="__main__")
state.write_text(str(script))
