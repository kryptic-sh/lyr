# Small bugs on each platform

2026-10-20

Each has one fix; none has been reproduced unless it says so.

- **macOS volume:** `sink`, `source` and `nodes` in `lyr_sources::audio::macos`
  turn `volume`'s `None` into 0, so a device with no volume control shows 0 %
  while it plays at its own level. `Sink`, `Source` and the menu's rows need an
  `Option`.
- **macOS power-profile click:** it logs that `cycle_profile` is not
  implemented. Open the Battery pane, as Windows' click opens Settings
  (`settings::Page::Power`, compiled for Windows and tests only).
- **GPU choice:** `save` in `apps/lyr/src/gpu.rs` builds its partial file from
  `path.display()`, which replaces the bytes it cannot print, so under a state
  directory that is not UTF-8 the choice is lost.
- **Windows bare names:** `apps/lyr/src/exec.rs` names `cmd` and `explorer.exe`
  without a path. Rust's `Command` looks in the directory of lyr's own
  executable before the system directories, so one placed beside `lyr.exe` runs
  in its place. Name the system directory's copy (`GetSystemDirectoryW`, or
  `%SystemRoot%`).
- **Windows Bluetooth radio:** its `StateChanged` is followed only when an
  adapter was there at start (`lyr_sources::bluetooth::windows`), so a radio
  switched on later is not seen until a restart.
- **Handset icon:** a handset's form factor reads `handset`, which matches none
  of the port kinds (`PORTS` in `lyr_core::audio`), so it gets no `phone` icon.
  lyr's own Windows code read it as `phone`.
- **AUR font:** `apps/lyr/Cargo.toml`'s `[package.metadata.kryptic.aur]`
  `depends` lists no font, so a fresh AUR install draws every icon as an empty
  box. Add `ttf-hack-nerd`, checking that it carries the Propo family.
- **Desktop entries in subdirectories:** an id the spec maps to a subdirectory
  (`kde-foo` as `kde/foo.desktop`) is looked for only as the flat file, so such
  an app's notification gets no icon from it.
