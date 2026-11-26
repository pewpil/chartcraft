#!/usr/bin/env bash
# Build a ChartCraft AppImage from app/target/release/chartcraft.
#
# Usage:
#   packaging/linux/build-appimage.sh            # build dist/chartcraft-<ver>-linux-<arch>.AppImage
#   packaging/linux/build-appimage.sh --install  # build, then install into ~/Applications
#
# Requirements: a release build in app/ and appimagetool on PATH (or APPIMAGETOOL=/path).
# APPIMAGE_RUNTIME_FILE=/path sets the AppImage type-2 runtime explicitly.
set -euo pipefail

here=$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
root=$(CDPATH= cd -- "$here/../.." && pwd)
bin="$root/app/target/release/chartcraft"
cli="$root/app/target/release/chartcraft-cli"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/app/Cargo.toml" | head -n 1)
arch=$(uname -m)
outdir=${OUT_DIR:-"$root/dist"}
work=${WORK_DIR:-"${TMPDIR:-/tmp}/chartcraft-appimage"}
appdir="$work/ChartCraft.AppDir"

if [ ! -x "$bin" ]; then
    echo "No release binary at $bin" >&2
    echo "Build it first: (cd \"$root/app\" && cargo build --release)" >&2
    exit 1
fi
if [ ! -x "$cli" ]; then
    echo "No CLI at $cli (the MCP server lives there)" >&2
    echo "Build the whole workspace: (cd \"$root/app\" && cargo build --release)" >&2
    exit 1
fi
if [ -z "$version" ]; then
    echo "Couldn't read the version from $root/app/Cargo.toml" >&2
    exit 1
fi

tool=${APPIMAGETOOL:-$(command -v appimagetool || true)}
if [ -z "$tool" ]; then
    echo "appimagetool not found. Set APPIMAGETOOL=/path/to/appimagetool or put it on PATH." >&2
    exit 1
fi

rm -rf "$appdir"
mkdir -p "$appdir/usr/bin" \
    "$appdir/usr/share/applications" \
    "$appdir/usr/share/icons/hicolor/128x128/apps" \
    "$appdir/usr/share/icons/hicolor/256x256/apps"

install -m755 "$bin" "$appdir/usr/bin/chartcraft"
install -m755 "$cli" "$appdir/usr/bin/chartcraft-cli"
install -m755 "$here/AppRun" "$appdir/AppRun"
install -m644 "$here/io.github.pewpil.chartcraft.desktop" "$appdir/usr/share/applications/io.github.pewpil.chartcraft.desktop"
install -m644 "$here/io.github.pewpil.chartcraft-128.png" "$appdir/usr/share/icons/hicolor/128x128/apps/io.github.pewpil.chartcraft.png"
install -m644 "$here/io.github.pewpil.chartcraft-256.png" "$appdir/usr/share/icons/hicolor/256x256/apps/io.github.pewpil.chartcraft.png"
install -m644 "$here/io.github.pewpil.chartcraft.desktop" "$appdir/io.github.pewpil.chartcraft.desktop"
install -m644 "$here/io.github.pewpil.chartcraft-256.png" "$appdir/io.github.pewpil.chartcraft.png"
ln -sfn io.github.pewpil.chartcraft.png "$appdir/.DirIcon"

# Licence texts travel with the binary distribution.
mkdir -p "$appdir/usr/share/licenses/chartcraft"
install -m644 "$root/LICENSE" "$appdir/usr/share/licenses/chartcraft/LICENSE"
install -m644 "$root/app/assets/fonts/OFL.txt" "$appdir/usr/share/licenses/chartcraft/OFL-NotoSans.txt"

mkdir -p "$outdir"
out="$outdir/chartcraft-$version-linux-$arch.AppImage"
runtime_args=()
if [ -n "${APPIMAGE_RUNTIME_FILE:-}" ]; then
    runtime_args=(--runtime-file "$APPIMAGE_RUNTIME_FILE")
fi
(cd "$outdir" && ARCH="$arch" APPIMAGE_EXTRACT_AND_RUN=1 "$tool" --no-appstream "${runtime_args[@]}" "$appdir" "$out")
echo "Built $out"

if [ "${1:-}" = "--install" ]; then
    dest="$HOME/Applications/$(basename "$out")"
    mkdir -p "$HOME/Applications"
    install -m755 "$out" "$dest"
    # The launcher's Craft gateway finds <app>-cli beside the AppImage and starts it as
    # `chartcraft-cli mcp`; agents can also run it directly.
    install -m755 "$cli" "$HOME/Applications/chartcraft-cli"
    data=${XDG_DATA_HOME:-"$HOME/.local/share"}
    install -Dm644 "$here/io.github.pewpil.chartcraft.desktop" "$data/applications/io.github.pewpil.chartcraft.desktop"
    install -Dm644 "$here/io.github.pewpil.chartcraft-128.png" "$data/icons/hicolor/128x128/apps/io.github.pewpil.chartcraft.png"
    install -Dm644 "$here/io.github.pewpil.chartcraft-256.png" "$data/icons/hicolor/256x256/apps/io.github.pewpil.chartcraft.png"
    mkdir -p "$HOME/.local/bin"
    ln -sfn "$dest" "$HOME/.local/bin/chartcraft"
    echo "Installed $dest"
fi
