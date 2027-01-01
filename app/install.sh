#!/bin/bash
# Builds CAD chat as a Flatpak and installs it for the current user. Run it again to update.
# "./install.sh --remove" uninstalls; your settings and chats are kept.
# "./install.sh --bundle" packs the installed app into one file, to install on another computer.
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"

id=org.dutchsoftware.cadchat
# Not in target/: cargo hangs when it finds this there.
work=${XDG_CACHE_HOME:-$HOME/.cache}/cadchat-flatpak

case ${1:-} in
--remove)
    flatpak uninstall --user --noninteractive "$id"
    echo "Removed CAD chat. Your settings and chats are still in ~/.var/app/$id."
    exit
    ;;
--bundle)
    flatpak info --user "$id" >/dev/null
    echo "Packing the app, this takes a minute or two..."
    flatpak build-bundle "${XDG_DATA_HOME:-$HOME/.local/share}/flatpak/repo" "$work/cadchat.flatpak" \
        "$id" master --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo
    echo "Made $work/cadchat.flatpak"
    echo "On the other computer: flatpak install --user cadchat.flatpak"
    exit
    ;;
"") ;;
*)
    echo "Usage: $0 [--remove | --bundle]" >&2
    exit 2
    ;;
esac

flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak info org.flatpak.Builder >/dev/null 2>&1 ||
    flatpak install --user --noninteractive flathub org.flatpak.Builder
flatpak run org.flatpak.Builder --user --install --force-clean --install-deps-from=flathub \
    --state-dir="$work/state" "$work/build" "$id.yml"

# The first time, use the project that this app is part of.
setting=$HOME/.var/app/$id/config/cadchat/project
if [ ! -e "$setting" ] && [ -f ../watch.py ]; then
    mkdir -p "$(dirname "$setting")"
    realpath .. >"$setting"
fi
echo "Installed CAD chat. Restart it if it is running."
