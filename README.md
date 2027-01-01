# 3D models with build123d

Start the viewer, then open http://127.0.0.1:3939/viewer in a browser:

    uv run python -m ocp_viewer --host 127.0.0.1

Build a model (exports to `exports/` and updates the viewer):

    uv run python models/test_block.py

Or re-run models automatically each time you save them (in a second terminal):

    uv run python watch.py

Dimensions are at the top of each script in `models/`.

AI agents: see `AGENTS.md` for the full workflow.
