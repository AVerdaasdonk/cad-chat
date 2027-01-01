# 3D models with build123d

## CAD chat

A KDE app to make models by chatting with Claude, with the 3D viewer next to the
chat. It uses Claude Code, which must be installed and logged in on your system.

### Installing

    app/install.sh

This builds the app as a Flatpak and installs it for your user, without sudo.
Nothing is installed on the system itself. The first time takes longer, because
Flatpak downloads the KDE runtime and SDK. Start CAD chat from the application
menu, or with:

    flatpak run org.dutchsoftware.cadchat

- **Updating:** run `app/install.sh` again after the code has changed, then
  restart the app.
- **Removing:** `app/install.sh --remove`. Your settings and chats stay in
  `~/.var/app/org.dutchsoftware.cadchat`. The build files in
  `~/.cache/cadchat-flatpak` can be deleted at any time.
- **Moving to a newer Qt:** the app keeps its own Qt, separate from the system's.
  In `app/org.dutchsoftware.cadchat.yml`, raise `runtime-version` and
  `base-version` together, then run `app/install.sh` again. Check first that
  Flathub has both versions: `flatpak remote-ls --user flathub -a --columns=ref |
  grep -E 'org.kde.Sdk/|qtwebengine.BaseApp/'`.

Claude Code, Python and Bambu Studio run outside the Flatpak sandbox, so the app
has permission to start programs on your system. The sandbox is therefore only a
way to package the app, not a protection.

## Without the app

Start the viewer, then open http://127.0.0.1:3939/viewer in a browser:

    uv run python -m ocp_viewer --host 127.0.0.1

Build a model (exports to `exports/` and updates the viewer):

    uv run python models/test_block.py

Or re-run models automatically each time you save them (in a second terminal):

    uv run python watch.py

Dimensions are at the top of each script in `models/`.

AI agents: see `AGENTS.md` for the full workflow.
