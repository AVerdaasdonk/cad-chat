#!/bin/bash
# Checks the code inside the Flatpak SDK: formatting, clippy and the tests. Run install.sh first.
# "./check.sh <cargo arguments>" runs cargo there, e.g. "./check.sh update".
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"

id=org.dutchsoftware.cadchat
version=$(sed -n "s/^runtime-version: '\(.*\)'$/\1/p" "$id.yml")
work=${XDG_CACHE_HOME:-$HOME/.cache}/cadchat-flatpak/check-$version
if [ ! -e "$work/sdk/metadata" ]; then
    mkdir -p "$work"
    flatpak build-init --base=io.qt.qtwebengine.BaseApp --base-version="$version" \
        --sdk-extension=org.freedesktop.Sdk.Extension.rust-stable \
        "$work/sdk" "$id" org.kde.Sdk org.kde.Platform "$version"
fi
cargo() {
    # LD_LIBRARY_PATH: the tests need QtWebEngine from the base app.
    flatpak build --share=network --filesystem="$PWD" --filesystem="$work" \
        --env=CARGO_HOME="$work/cargo" --env=CARGO_TARGET_DIR="$work/target" \
        --env=CPLUS_INCLUDE_PATH=/app/include --env=LIBRARY_PATH=/app/lib --env=LD_LIBRARY_PATH=/app/lib \
        "$work/sdk" bash -c 'PATH=$PATH:/usr/lib/sdk/rust-stable/bin; cd "$1"; shift; exec cargo "$@"' \
        bash "$PWD" "$@"
}

if [ $# -gt 0 ]; then
    cargo "$@"
    exit
fi
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
