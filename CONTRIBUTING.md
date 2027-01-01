# Contributing

Bug reports and pull requests are welcome. For a bug, mention your distribution, the app's
version and what the **Log** button shows. Check the log for private paths first.

## Where things are

`app/` is the app: logic in Rust (with [cxx-qt](https://github.com/KDAB/cxx-qt)), interface
in QML. The rest is a project as the app uses it, and the starting point for new projects.
[AGENTS.md](AGENTS.md) describes the files and the pitfalls, for people too.

## Building and checking

    app/install.sh      # builds the Flatpak and installs it for your user
    app/check.sh        # formatting, clippy and tests, inside the Flatpak SDK

Run `install.sh` first: it downloads the KDE runtime and SDK, which `check.sh` needs. Both
keep their files in `~/.cache/cadchat-flatpak`, which can be deleted at any time.
`app/check.sh <arguments>` runs cargo in the SDK, for example `app/check.sh update`.

- `app/install.sh --bundle` packs the installed app into one file, for another computer.
- `app/install.sh --remove` uninstalls it and keeps your settings and chats.

Don't commit 3MF files: they can contain your Bambu Lab user ID.

## Moving to a newer Qt

The app keeps its own Qt, separate from the system's. In `app/Software.Dutch.cad-chat.yml`,
raise `runtime-version` and `base-version` together and run `app/install.sh` again. Check
first that Flathub has both versions:

    flatpak remote-ls --user flathub -a --columns=ref | grep -E 'org.kde.Sdk/|qtwebengine.BaseApp/'

## Releasing

1. Raise `version` in `app/Cargo.toml` and run `app/check.sh update -p cadchat`, so that
   `Cargo.lock` follows.
2. Add the release to `app/Software.Dutch.cad-chat.metainfo.xml`.
3. Commit and push, then tag that commit: `git tag v1.2.3 && git push origin v1.2.3`.

GitHub Actions builds the Flatpak and attaches it to a release. It refuses a tag that does not
match both files. A Flatpak repository can fetch `cadchat-x86_64.flatpak` from the latest
release.
