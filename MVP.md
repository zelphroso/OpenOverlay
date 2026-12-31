# OpenOverlay MVP: build spec for Claude Code

## What it is
An overlay for the desktop and anything fullscreen on Linux. Wayland first, KDE Plasma as the only MVP target.

## Stack
- Rust for the core; Qt 6 Quick (QML) for the interface, bridged with CXX-Qt (pin the version)
- LayerShellQt for the overlay surface (check its license is compatible with dynamic linking from Apache-2.0)
- License: Apache-2.0
- Keep dependencies few. Ask before adding one.

## How to work
- Do the milestones in order. Stop after each one and tell me what to test on my desktop.
- Check library APIs and command-line flags against what is installed. Do not guess.
- Never claim something works if it has not been run. Label untested parts.
- Explain the design choice in a few lines at each milestone.
- Commit small. Update ROADMAP.md as items are tested.

## Milestone 1: prove the risky part
1. Transparent layer-shell surface above any fullscreen app
2. Super + Grave toggle through the XDG GlobalShortcuts portal, keybind changeable
3. `openoverlay toggle` command talking to the running instance, as a fallback to bind by hand
4. Cursor is freed on open and returned on close, including from a game that locks the pointer
5. **Panic key** (default Super + Shift + Grave): hide everything and release all input

Stop here if 1 or 4 fails on real hardware, and report why.

## Milestone 2: shell
- Title at top center, 50% opacity, shown while open. `Title` setting takes custom text or an image (size capped)
- Widgets can be dragged; each has settings and appearance options
- Opacity, adjustable:

| Context | Idle | Hover |
|---|---|---|
| Over fullscreen | 20% | 70% |
| Desktop | 80% | 100% (proposed, confirm with me) |

- Pinning: Unpinned -> "Show when X is fullscreened" or "Always" -> click pin again to unpin
- Pinned widgets are click-through while the overlay is closed
- "X is fullscreen" detection differs per compositor; KDE may need a small KWin script
- Positions, sizes, pins and settings survive restarts (`~/.config/openoverlay/`)

## Milestone 3: four widgets
- Clock
- Hardware: CPU and RAM; GPU only where it can be read reliably
- Now playing, over MPRIS
- Pinned snippet: copied text or a screenshot of a selected region (browser lookups)

## Milestone 4: capture
Wrap existing tools. Do not write a capture backend.
- Screenshot, full screen or selection: Spectacle
- Record, full screen or selection, and instant replay: GPU Screen Recorder
- `Capture` settings tab: tool choice (bundled defaults or the user's own apps), save folder, FPS, replay length
- Show only actions the chosen tool supports; a missing tool gets a plain message
- Stop recordings cleanly on quit

## Milestone 5: install
- `install.sh` and `uninstall.sh` for manual install from GitHub, into the user's home folder
- `install.sh` lists missing dependencies in plain words
- Flatpak manifest. **Try it during milestone 1**, because the sandbox may block hardware stats, app detection and launching host tools. Report what permissions it needs.
- App menu entry and a 3-step welcome screen: hotkey, panic key, pinning
- Low idle cost: event-driven, nothing drawn while hidden

## Not in the MVP
- Developer widgets (design: an app installs a manifest in `~/.local/share/openoverlay/widgets/`; offered when the app runs; approved once by the user; separate process; ask again if it changes; a process name never grants trust)
- `OpenOverlay-extras`, Spotify queue (needs the Web API)
- Discord messages and call status (needs Discord's approval; never use a user token)
- Plasma widget import (experiment only), privacy mode, multi-monitor polish, X11, Hyprland, Sway, GNOME

## Done when
On KDE Plasma Wayland, over a real fullscreen app: open, move and pin widgets, close, restart, and find them where you left them. The panic key always works.
