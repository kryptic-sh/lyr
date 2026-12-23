# crcbl

lyr's windows, GPU, UI draw pass, fonts, images, audio mixer and Windows
notifications come from crcbl. This records what lyr asked of it, what is still
open on crcbl's side, and behaviour of crcbl that lyr's code leans on.

## What lyr asked for

One joint list for lyr and pikr (the owner's decision: pikr moved to crcbl too).
S1 – S15 went to crcbl on 2026-10-15; S16 – S27 are pikr's further needs, sent
the same day; lyr took on S9, S12, S17, S19 and S22 on 2026-10-16, when its
menus and notification centre became its own; S28 was added that day. crcbl's
backlog cites the rows by number.

| #   | Requirement                                                                                                                                                                                                                                                                   | lyr | pikr |
| --- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --- | ---- |
| S1  | Wayland layer surfaces: layer, anchors, exclusive zone, margins, keyboard interactivity (none / exclusive / on-demand)                                                                                                                                                        | yes | yes  |
| S2  | Create a surface on a chosen output                                                                                                                                                                                                                                           | yes |      |
| S3  | Popups parented to a surface: `xdg_popup` (including on layer surfaces), positioned screen windows on Win32 and AppKit                                                                                                                                                        | yes |      |
| S4  | Win32 appbar windows (`SHAppBarMessage`), tool, topmost and no-activate styles                                                                                                                                                                                                | yes |      |
| S5  | AppKit non-activating `NSPanel` with a window level and Spaces behaviour                                                                                                                                                                                                      | yes |      |
| S6  | Cross-thread wake proxy for `wait_events`                                                                                                                                                                                                                                     | yes | yes  |
| S7  | Output enumeration and hotplug events on every backend, with name, scale and work area                                                                                                                                                                                        | yes |      |
| S8  | Centred, borderless, focused, topmost toplevel on Win32 and AppKit                                                                                                                                                                                                            |     | yes  |
| S9  | Keyboard: XKB keymaps, modifiers, repeat, compose; text-input-v3 IME preedit and commit                                                                                                                                                                                       | yes | yes  |
| S10 | The UI draw pass usable without the 3D renderer                                                                                                                                                                                                                               | yes | yes  |
| S11 | Fonts by family name from the system, or font bytes the app found itself                                                                                                                                                                                                      | yes | yes  |
| S12 | Rich text spans, images, and a virtualised list in `crcbl-ui`                                                                                                                                                                                                                 | yes | yes  |
| S13 | Cold start to the first presented frame under 500 ms                                                                                                                                                                                                                          |     | yes  |
| S14 | Accessibility (AccessKit)                                                                                                                                                                                                                                                     |     | yes  |
| S15 | Published to crates.io with a declared `rust-version`                                                                                                                                                                                                                         | yes | yes  |
| S16 | Transparent, per-pixel-alpha surfaces on layer-shell, Win32 and AppKit                                                                                                                                                                                                        | yes | yes  |
| S17 | Focus gained and lost events on layer surfaces, and reliable first-key delivery                                                                                                                                                                                               | yes | yes  |
| S18 | FreeBSD Wayland build                                                                                                                                                                                                                                                         |     | yes  |
| S19 | Deadline or timer wake of `wait_events` (caret blink)                                                                                                                                                                                                                         | yes | yes  |
| S20 | Pointer input for lists and modules: hover, click, cursor shape, discrete and high-resolution wheel; scrollbar handle styling                                                                                                                                                 | yes | yes  |
| S21 | `wp_fractional_scale_v1` on layer surfaces, not only toplevels                                                                                                                                                                                                                | yes | yes  |
| S22 | Colour emoji (COLR / CBDT / sbix) with per-glyph font fallback, and text measurement                                                                                                                                                                                          | yes | yes  |
| S23 | The CSS subset pikr's `default.css` uses, through crcbl-ui's stylesheet or an `hjkl-css` mapping                                                                                                                                                                              |     | yes  |
| S24 | RGBA upload of bitmaps the app rasterised itself (tray icons, pikr's SVG icons)                                                                                                                                                                                               | yes | yes  |
| S25 | A clean exit from the event loop                                                                                                                                                                                                                                              | yes | yes  |
| S26 | No usable GPU: a software fallback, or a documented, clear failure                                                                                                                                                                                                            | yes | yes  |
| S27 | Win32 tool window kept out of the taskbar and Alt-Tab, taking foreground focus on a hotkey launch                                                                                                                                                                             |     | yes  |
| S28 | One image and asset crate for both apps: PNG, JPEG and SVG (at a size and scale) to straight RGBA8; raw-buffer conversions (SNI ARGB32, notification `image-data`, Win32 BGRA); resizing; XDG icon-theme lookup with a cache; limits for untrusted input; CPU only and `Send` | yes | yes  |

## Still open on crcbl's side

crcbl's own
[backlog](https://github.com/kryptic-sh/crcbl/tree/main/docs/backlog) says what
it has not done. What lyr waits on there is AccessKit
([not turned on](backlog/accesskit.md)) and the CoreAudio backend of
`crcbl-mixer` ([macOS audio](backlog/macos-audio-on-crcbl-mixer.md)).

Impossible, so refused: D3D12 off Windows, Metal off Apple, a software Metal,
and screen reservation on AppKit. Since 0.17.2 `crcbl-vk` presents to a
transparent Win32 window too, on adapters with the external memory and semaphore
extensions; lyr still [asks for D3D12 first](surfaces.md#presenting).

## Behaviour lyr leans on

- **`set_panel` resizes a panel in place** (toasts, the menus, the bars on a
  reload). On Wayland, a panel on screen that asks for a new size of its own
  gets that `Resized` queued at once; a stretched axis (a bar's length) or a
  panel off screen waits for the compositor's configure; a size that stands
  sends nothing. D3D12 refuses `ResizeBuffers` with frames in flight, so
  `Presenter` drains before every reconfigure and lyr does not.
- **The frame gate** ([surfaces.md](surfaces.md#presenting)).
- **One `SharedGpu` for every surface** ([surfaces.md](surfaces.md#presenting)).
- **A Win32 wait returns when its queue drain records an event**; before crcbl
  0.12.1 a drained `WM_MOUSELEAVE` waited for the next wake-up, which left
  tooltips up.
- **crcbl logs through `log`**: lyr's `tracing-subscriber` needs `tracing-log`,
  or every crcbl record is dropped.
- **crcbl's Windows crates** (`crcbl-mixer`, `crcbl-dx12`, `crcbl-dcomp`, at
  0.22.0) still use the umbrella `windows` 0.62, which builds beside the 0.100
  crates lyr's own code uses; no type crosses between them.
