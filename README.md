# CAD chat

Design 3D-printable parts by chatting with Claude, with the 3D model next to the chat.

![CAD chat with a 3D model on the left and the conversation on the right](docs/screenshot.png)

Describe what you need and give the measurements. Claude writes the model as a short
Python script with [build123d](https://build123d.readthedocs.io), the 3D view updates
when the script is saved, and the exported STL opens in Bambu Studio for printing.

- **You can change everything.** A model is a script with its dimensions at the top.
- **Claude knows what you see:** the open model, build errors and a picture of the 3D view.
- **You stay in control.** The app shows what Claude wants to run or write, with buttons to
  allow or decline it, unless your Claude Code settings already allow it. You start the
  print yourself, in Bambu Studio.

CAD chat is a KDE app written in Rust and Kirigami, and packaged as a Flatpak.

## What you need

- Linux on a regular Intel or AMD PC (x86_64), with [Flatpak](https://flatpak.org/setup/).
  It is made for and tested on KDE Plasma with Wayland.
- [Claude Code](https://claude.com/claude-code), installed and logged in. The app uses your
  own account, so its limits or costs apply.
- [uv](https://docs.astral.sh/uv/), which sets up Python and the CAD libraries
  (about 600 MB, downloaded once).
- Optional: Bambu Studio as a Flatpak (`com.bambulab.BambuStudio`), to slice and print.

## Installing

Download `cadchat-x86_64.flatpak` from the
[releases](https://github.com/AVerdaasdonk/cad-chat/releases) and install it:

    flatpak install --user cadchat-x86_64.flatpak

Or build it yourself. This needs no sudo and installs nothing on the system itself:

    git clone https://github.com/AVerdaasdonk/cad-chat.git
    cad-chat/app/install.sh

To update, install the newer file, or run `git pull` and `app/install.sh` again.
To remove the app, run `flatpak uninstall --user Software.Dutch.cad-chat`. Your settings
and chats stay in `~/.var/app/Software.Dutch.cad-chat`.

## Getting started

1. Open CAD chat and choose **New Project…**. A project is a folder with your models, a few
   tools and a guide for Claude.
2. Using another printer than a Bambu Lab P1S? Change it under *Setup* in the project's
   `AGENTS.md`, and change `PRINTER` and `PROCESS` in `tools/slice.py`.
3. Describe a part, for example: *"A hook for a round 19 mm handlebar, to hang an extension
   cable on."*

Measure twice, and print a small test piece before a part that has to fit something.

**⋮ → Project Folder…** opens another project. This repository is one too, with a few
example models in `models/`; run `uv sync` in it first.

## Security and privacy

- **The Flatpak sandbox does not protect your system here.** Claude Code, Python and Bambu
  Studio run outside it, so the app has permission to start programs on your system. Read
  what Claude asks before you allow it.
- **Models are programs.** They run as soon as they are saved, so only open projects that
  you trust.
- Your messages, the open model's status and a picture of the 3D view go to Claude through
  Claude Code. The app itself sends nothing elsewhere and keeps your chats on your PC.

## Without the app

The models also work from a terminal, with the viewer in a browser:

    uv run python -m ocp_viewer --host 127.0.0.1    # then open http://127.0.0.1:3939/viewer
    uv run python watch.py                          # in a second terminal: builds on save

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for building, checking and releasing. AI agents:
see [AGENTS.md](AGENTS.md).

## Licence

CAD chat is free software under the [GPL, version 3 or later](LICENSE). The licence does not
cover the models that you make with it.

This is an independent project, not affiliated with or endorsed by Anthropic, Bambu Lab, KDE
or IKEA. Their names belong to their owners.
