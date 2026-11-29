# Changelog

## 2.2.0 — 2026-11-29

Current main working build on Linux, installed to `/usr/bin/soundcore-desktop`
and launched by `~/.config/autostart/soundcore-desktop.desktop`.

> **Not tested.** The test suite was not run for this release. See
> "Verification" below for the only checks that were actually performed —
> everything outside that list is unverified.

### Added

- Tray: **Restart** item (`000a9b5`).
- Tray: **Reconnect device** and **Open log** items (`0615f83`).
- In-window **Reconnect**, **Open log** and **Restart** controls (`7ed7342`).
- **Export diagnostics**, expanded device state reporting (`4716796`).
- `--version` / `-V` flag. The app previously ignored unknown arguments and
  booted as normal, so an installed binary could not report which build it
  was; the only way to tell two builds apart was the file's mtime.
- Startup warning when the session has no display backend this build can
  drive. gpui is built Wayland-only here (x11 additionally needs
  `libxkbcommon-x11-dev`); on an X11-only session gpui falls back to a
  headless connection, `open_main_window` returns `Ok`, and the window simply
  never draws with nothing in the log to explain it.

### Fixed

- Worker heartbeat now reports useful state on a fresh start instead of
  staying silent until the first device event (`71b8324`).
- Charging-flag handling (`4716796`).
- `reconnect_link` on non-Linux targets now logs a warning instead of being a
  silently-successful no-op. The Reconnect control is offered on every
  platform and would otherwise look broken with nothing in the log.

### Verification

What was actually checked on this machine (GNOME Wayland, AMD Rembrandt,
Soundcore Liberty 5 Pro Max / D1204 at `00:7F:1D:4E:D5:C8`):

- The app launches, selects a GPU and opens its window.
- The ksni tray item registers with gnome-shell and exposes all six menu
  entries: Open, Reconnect device, Open log, Export diagnostics, Restart,
  Quit.
- Clicking **Open** from the tray menu opens the main window.
- The worker connects to the D1204 and stores 8 settings; the heartbeat
  reports `connected`.
- The new display-backend warning stays silent on a Wayland session (its
  negative case).

What was **not** checked:

- `cargo test` — not run at all.
- Every tray and in-window action except **Open**: Reconnect device, Open log,
  Export diagnostics, Restart and Quit were not exercised.
- The display-backend warning's positive cases (X11-only, and no display at
  all) were not reproduced.
- The non-Linux `reconnect_link` warning is unreachable on Linux and was not
  tested on any other platform.
- Windows: not built, not run.

Some of the above was verified against the 2.1.0 debug build immediately
before the version bump, not against this exact release binary.
