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
- **On another computer:** `app/install.sh --bundle` packs the installed app into one
  file. Copy it over and run `flatpak install --user cadchat.flatpak` there; nothing
  has to be built. That computer also needs Claude Code (logged in) and
  [uv](https://docs.astral.sh/uv/). To update it later, repeat these steps.
- **Removing:** `app/install.sh --remove`. Your settings and chats stay in
  `~/.var/app/org.dutchsoftware.cadchat`. The build files in
  `~/.cache/cadchat-flatpak` can be deleted at any time.
- **Moving to a newer Qt:** the app keeps its own Qt, separate from the system's.
  In `app/org.dutchsoftware.cadchat.yml`, raise `runtime-version` and
  `base-version` together, then run `app/install.sh` again. Check first that
  Flathub has both versions: `flatpak remote-ls --user flathub -a --columns=ref |
  grep -E 'org.kde.Sdk/|qtwebengine.BaseApp/'`.

### From your own Flatpak repository

GitHub Actions builds each release, a server at home adds it to a signed Flatpak
repository, and your PCs install and update from that. The server is kept
separately, in `~/repository/flatpak-repo`.

**Releasing.** Raise `version` in `app/Cargo.toml`, run `app/check.sh update -p cadchat`
so that `Cargo.lock` follows, commit and push. Then tag that commit:

    git tag v0.4.0 && git push origin v0.4.0

`.github/workflows/flatpak.yml` attaches `cadchat-x86_64.flatpak` to a GitHub release.
It refuses a tag that does not match `app/Cargo.toml`.

**The server**, once: add `AVerdaasdonk/cad-chat:cadchat-x86_64.flatpak` to `SOURCES`,
give its GitHub token read access to this repository, and restart the updater.

**Each PC**, with the address of your server:

    flatpak install --user http://nas.local:8080/org.dutchsoftware.cadchat.flatpakref

If the PC already has the repository, `flatpak install --user home
org.dutchsoftware.cadchat` also works. After that, `flatpak update` or Discover brings
new versions. A PC that has the app from `install.sh` switches over with `flatpak
install --user --reinstall home org.dutchsoftware.cadchat`; settings and chats stay.

### Projects

A project is a folder with your models, the tools and a guide for Claude.
**⋮ → New Project…** makes an empty one. The app remembers which one is open;
**⋮ → Project Folder…** opens another. To use a copy of this repository on another
computer, run `uv sync` in it first.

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
