#!/bin/sh
# Remove what install.sh installed. Your settings in ~/.config/openoverlay
# are kept; delete that folder yourself if you want them gone.
set -eu

APP_ID=io.github.zelphroso.OpenOverlay
BIN="${HOME}/.local/bin/openoverlay"
DESKTOP="${XDG_DATA_HOME:-$HOME/.local/share}/applications/$APP_ID.desktop"

if [ -x "$BIN" ]; then
    "$BIN" quit >/dev/null 2>&1 || true
fi
rm -f "$BIN" "$DESKTOP"
echo "Removed $BIN and $DESKTOP"
echo "Shortcuts you assigned stay listed in your desktop's shortcut settings until you remove them there."
