<p align="center">
  <img src="assets/banner.png" width="100%" alt="OpenOverlay: an overlay for anything fullscreen on Linux">
</p>

<p align="center">
  <b>A light layer above anything fullscreen.</b><br>
  Press Super + Grave, get your cursor back, keep what you want on screen.
</p>

<p align="center">
  <a href="#planned-features">Features</a> ·
  <a href="#how-it-should-work">How it works</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="MVP.md">MVP spec</a> ·
  <a href="#license">License</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/status-planning-6BB8F0" alt="Status: planning">
  <img src="https://img.shields.io/badge/platform-Linux%20(Wayland%20first)-1668B8" alt="Platform: Linux, Wayland first">
  <img src="https://img.shields.io/badge/license-Apache--2.0-1668B8" alt="License: Apache-2.0">
</p>

---

> [!WARNING]
> OpenOverlay is in planning. There is no code to install yet, and everything below describes the design.

> [!NOTE]
> **Vibecoded disclaimer:** OpenOverlay is built with AI (Claude). The README, roadmap, build spec and banner were AI-generated, and the code is planned to be written with Claude Code.

## Why

Linux users deserve an overlay that is open, hackable and theirs: one that any app can add to.

---

## Planned features

- **One shortcut.** Super + Grave opens the overlay and frees your cursor. A panic key hides everything.
- **Quiet by default.** Faint over fullscreen apps, brighter on the desktop and on hover.
- **Pinning.** Keep a widget on screen when a chosen app is fullscreen, or always. Your layout is saved.
- **Widgets.** Clock, hardware use, now playing and pinned snippets first.
- **Capture.** Screenshots, recording and instant replay through Spectacle and GPU Screen Recorder, or your own apps.
- **Your title.** Custom text or an image at the top of the overlay.

**Later:** widgets from app developers, `OpenOverlay-extras`, Spotify queue, and Discord if Discord approves access.

---

## How it should work

| Pin state | When the widget shows |
|---|---|
| Unpinned | Only while the overlay is open |
| Fullscreen | Also whenever your chosen app is fullscreen |
| Always | All the time |

Rust does the work and Qt Quick draws it. The first target is KDE Plasma on Wayland. See the [MVP build spec](MVP.md).

## Install

Not available yet. Planned: Flatpak, and a manual install from GitHub.

---

## Contributing

Ideas and compositor reports are welcome while the design settles.

## License

[Apache-2.0](LICENSE). Use it, change it, make your own.

---

<p align="center">© 2026 Ven Robinson · zelphroso</p>
