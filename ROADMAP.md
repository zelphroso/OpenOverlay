# OpenOverlay roadmap

## MVP (see MVP.md)
- [ ] Overlay over any fullscreen app, hotkey, cursor release, panic key (milestone 1, status below)
- [ ] Title, pinning, opacity, saved layout
- [ ] Clock, hardware, now playing, pinned snippet
- [ ] Capture: screenshot, record, instant replay
- [ ] Manual install and Flatpak

## Later
- [ ] App developer widgets and docs
- [ ] OpenOverlay-extras, Spotify queue
- [ ] Discord (needs approval)
- [ ] Privacy mode, multi-monitor polish
- [ ] Hyprland, Sway, X11

## Milestone 1 status

A box is ticked only after it has been seen working on real hardware (KDE Plasma, Wayland). "Headless" means it passed in a nested KWin 6.8 session with no GPU, screen or input devices, which proves less.

- [ ] Transparent layer-shell surface above a fullscreen app. Headless: KWin places it in its overlay layer above a fullscreen window and gives it focus. Not yet seen on a screen, and not yet over a real game.
- [ ] Super + Grave through the GlobalShortcuts portal. Headless: the portal binds both shortcuts and triggering them through KDE's shortcut service works. Not tested: the first-run confirmation dialog and a real key press.
- [x] `openoverlay toggle` and the other commands. Headless only, but this part does not depend on hardware.
- [ ] Cursor freed on open and returned on close, including from a pointer-locked game. Not tested at all: it needs a real pointer and a real game.
- [ ] Panic key. Headless: hides everything and returns focus, from the shortcut and from `openoverlay panic`. Not tested: a real key press.
- [ ] Flatpak trial. Not attempted yet.
