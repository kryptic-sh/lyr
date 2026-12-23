# Architecture

What lyr is for, how it is put together, and the choices behind that which the
code does not show.

## What it is for

lyr replaces the owner's waybar setup, and with it swaync and the `krypt menu`
Wi-Fi, Bluetooth and audio menus, on Linux (Wayland), Windows and macOS. It
started because waybar's workspace module sends `dispatch workspace N`, which
Hyprland rejects under a Lua config.

- The built-in defaults are a port of the dotfiles' waybar `config.jsonc` and
  `style.css` (and swaync's settings), so an empty config looks and behaves like
  that bar. Where lyr differs on purpose is listed with the module or menu
  concerned.
- The calendar, the notification centre and the network, Bluetooth and audio
  menus are lyr's own rather than other programs' (the owner's decision,
  2026-10-16); what each platform has is in [modules.md](modules.md#platforms).
  On Linux lyr is the notification daemon.
- A bar is on screen all day: it repaints only on change and polls nothing where
  the platform pushes ([performance.md](performance.md)).

Not goals: reading waybar's JSON or CSS at run time (config is TOML, house
style; [an importer](config.md#from-waybar) converts the JSON half); a general
GUI toolkit (lyr draws a fixed set of widgets; pikr's
[backend research](https://github.com/kryptic-sh/pikr/blob/main/docs/gui-backend-research.md)
rejected a toolkit for the same reason); X11 on Linux; hosting other apps' tray
icons on Windows and macOS, which neither allows.

## Stack

- **crcbl** is the shell and GPU layer on all three platforms: one in-house
  foundation, shared with pikr, with what a bar needs added upstream
  ([crcbl.md](crcbl.md)).
- **Not the base:** floem (pikr's earlier stack), which rests on deep forks of
  floem and winit; iced with `iced_layershell`, which is layer-shell only, so
  Windows and macOS would still need appbar and panel work outside it.
- **A new dependency is the owner's call** (`AGENTS.md`). crcbl crates are
  pinned exactly, because any crcbl release may break.
- **Chosen over the usual crates:** crcbl's `crcbl-font` rather than `fontdb`,
  and `crcbl-image` rather than `image`, `resvg` and `freedesktop-icons`, so lyr
  and pikr share one implementation (the owner's choice).
- Releases depend on crates.io versions only: `cargo publish` rejects a git
  dependency, so a release waits for crcbl's.

## Shape

One process. The main thread owns the platform loop, the bar's state, the
renderer and every surface, which AppKit and Win32 require. Sources run off it
(a tokio runtime on Linux, threads on Windows and macOS; macOS's Bluetooth
observers alone are registered on the main thread, whose run loop IOBluetooth
delivers on), hand updates over a channel and wake the loop through crcbl's
`ShellWaker`; actions go back over channels to the source that carries them out.
The bar redraws because a source reported a change, not because of the click
that asked for it: a request the compositor refuses changes nothing on screen.

`lyr-core` and `lyr-config` hold no platform code, which keeps layout, drawing,
formats and calendar maths testable on every CI runner; `lyr-core` turns state,
config and theme into a draw list and hit regions. `lyr-shell` holds none
either: per-platform window work belongs in crcbl-shell. `lyr-sources` and
`lyr-wm` keep each platform in its own module behind `cfg`. The crates are
listed in [CONTRIBUTING.md](../CONTRIBUTING.md#repo-layout).

## Names

- Config is `~/.config/lyr/config.toml` on every platform; `%APPDATA%` is not
  used, so the dotfiles carry one path.
- The crates.io package is `lyr-bin`, since `lyr` there is another project's;
  the binary is `lyr`.
- The Wayland layer namespace is `lyr`, so compositor rules can match the bar.
- The Windows control pipe keeps Windows' default security (others may read,
  which cannot send a request); an owner-only DACL is
  [a provisional choice](backlog/provisional-defaults.md).
