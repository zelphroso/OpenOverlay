#!/bin/sh
# Build OpenOverlay and install it into your home folder. No root needed.
#   ~/.local/bin/openoverlay
#   ~/.local/share/applications/io.github.zelphroso.OpenOverlay.desktop
# The .desktop file is not optional: the desktop portal only grants global
# shortcuts to apps it can find one for.
set -eu

APP_ID=io.github.zelphroso.OpenOverlay
BIN_DIR="${HOME}/.local/bin"
APPS_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
cd "$(dirname "$0")"

# Find qmake the same way the build does: $QMAKE first, then the usual names.
QMAKE_BIN="${QMAKE:-}"
if [ -z "$QMAKE_BIN" ]; then
    for name in qmake6 qmake-qt6 qmake; do
        if command -v "$name" >/dev/null 2>&1; then QMAKE_BIN="$name"; break; fi
    done
fi

missing=""
add_missing() { missing="${missing}  - $1
"; }

command -v cargo >/dev/null 2>&1 || add_missing "Rust with Cargo (your distro's rust/cargo package, or https://rustup.rs)"
command -v c++ >/dev/null 2>&1 || command -v g++ >/dev/null 2>&1 || command -v clang++ >/dev/null 2>&1 \
    || add_missing "A C++ compiler (gcc-c++ / g++ / clang)"
if [ -z "$QMAKE_BIN" ]; then
    add_missing "Qt 6 development files, including qmake (qt6-base-dev, qt6-qtbase-devel or qt6-base)"
else
    case "$("$QMAKE_BIN" -query QT_VERSION)" in
        6.*) ;;
        *) add_missing "Qt 6 (found $("$QMAKE_BIN" -query QT_VERSION) at $QMAKE_BIN; set QMAKE to a Qt 6 qmake)" ;;
    esac
    [ -d "$("$QMAKE_BIN" -query QT_INSTALL_HEADERS)/QtQuick" ] \
        || add_missing "Qt 6 Quick development files (qt6-declarative-dev, qt6-qtdeclarative-devel or qt6-declarative)"
    [ -d "$("$QMAKE_BIN" -query QT_INSTALL_QML)/org/kde/layershell" ] \
        || add_missing "LayerShellQt with its QML module (layer-shell-qt; part of KDE Plasma 6)"
fi

if [ -n "$missing" ]; then
    printf 'OpenOverlay cannot be built yet. Please install:\n%s' "$missing" >&2
    exit 1
fi

echo "Building (the first build takes a few minutes)..."
QMAKE="$QMAKE_BIN" cargo build --release --locked

mkdir -p "$BIN_DIR" "$APPS_DIR"
install -m 755 target/release/openoverlay "$BIN_DIR/openoverlay"
# The portal ignores a .desktop file whose program it cannot find, so point
# Exec at the installed binary by full path.
sed "s|^Exec=.*|Exec=$BIN_DIR/openoverlay|" "data/$APP_ID.desktop" > "$APPS_DIR/$APP_ID.desktop"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true

echo "Installed $BIN_DIR/openoverlay"
case ":$PATH:" in
    *":$BIN_DIR:"*) echo "Start it with: openoverlay" ;;
    *) echo "Note: $BIN_DIR is not on your PATH. Start it with: $BIN_DIR/openoverlay" ;;
esac
