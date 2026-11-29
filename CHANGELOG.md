# Changelog

## 2.3.0 — 2026-11-29

Audio-focused release. Adds the full EQ preset table and completes the
Device Information rows.

> **Not tested on hardware.** The earbuds were unreachable
> (`br-connection-page-timeout`) for most of this work. The protocol test
> suite passes (249), and the preset table was verified structurally, but the
> new rows and most presets were not seen on a live device. Specifics below.

### Fixed

- **EQ presets were wrong** (`c075b8a`). The D1204 table was a four-entry
  stub with two defects:
  - **Wrong ids.** `Classical` sat at id 3, which every other Soundcore model
    uses for `BassReducer` — so choosing "Classical" asked the earbuds for a
    bass cut. Canonical numbering puts it at 4.
  - **Wrong gains.** `Acoustic` was `[10, 40, 0, 0, 0, 0, 0, 0]` against a
    canonical `[40, 10, 20, 20, 40, 40, 40, 20]` — first two swapped, rest
    flat.

  Replaced with the canonical table shared across ~20 models: **22 presets**
  (ids 0–21) with correct gains. `BassBooster` keeps id 2; the Space-series
  `0x7e7e` is a per-model quirk, not a general rule.

### Added

- Charging-case firmware (TLV tag 9) as a read-only Device Information row,
  completing the identity set alongside serial and per-earbud firmware.
- Read-only rows for state the device already reported but never surfaced:
  adaptive ANC sensitivity level (tag 37 high nibble), environment detection
  (tag 36 byte 1), and spatial effect mode — Fixed vs Head Tracking
  (tag 44 byte 1). All reuse existing SettingIds, so no new i18n keys.

### Verification

- `cargo test --lib` on the protocol crate: **249 passed, 0 failed.**
- Preset table checked structurally: 22 entries, contiguous unique ids 0–21,
  `Classical` = 4, `BassReducer` = 3.
- Preset ids 0–4 are corroborated by a live capture that caught the device
  reporting id 4 while the app defined only 0–3.

Not verified:

- Preset ids 5–21 follow the shared table but were not individually confirmed
  on a Liberty 5 Pro Max. A wrong id yields a wrong EQ curve — audio-only and
  reversible by picking another preset.
- The new Device Information rows were not seen rendering on hardware.
- Windows: not built, not run.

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
