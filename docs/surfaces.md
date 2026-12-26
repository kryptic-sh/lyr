# Surfaces, input and rendering

lyr's windows are crcbl-shell's; `lyr-shell` is the bar policy over it.

## Window kinds

- **Bar:** a strip along one edge of one output that reserves its space, never
  takes the keyboard, and shows on every workspace above normal windows.
- **Popup:** anchored to a module's rectangle on a bar and opened only from the
  pointer: tooltips, the power menu, tray menus.
- **Panel:** a surface on an output, not parented to a bar: the clock panel and
  the Wi-Fi, Bluetooth and audio menus, which a key binding can open, and the
  toasts. The menus are panels rather than popups because a Wayland popup's grab
  needs the serial of the input event that opened it, and a request over the
  control socket has none.

| Concern        | Linux (Wayland)                                   | Windows     | macOS                                      |
| -------------- | ------------------------------------------------- | ----------- | ------------------------------------------ |
| Bar            | layer surface with an exclusive zone, layer `top` | appbar      | non-activating `NSPanel` over the menu bar |
| Reserves space | yes                                               | yes         | **no**: there is no API                    |
| Popups         | `xdg_popup` on the layer surface, menus grabbing  | tool window | child `NSPanel`                            |
| Panels         | overlay layer surface                             | tool window | key-capable `NSPanel`                      |
| GPU            | Vulkan                                            | D3D12       | Metal                                      |

- **macOS placement** ([a provisional choice](backlog/provisional-defaults.md)):
  the bar sits in the menu-bar strip, as SketchyBar does, and the user turns on
  "Automatically hide and show the menu bar"; until then it overlaps windows.
- **Windows:** the taskbar stays and the two appbars stack; lyr does not touch
  it, and the tray lives there. The bar hides while an app is full screen on its
  monitor (`ABN_FULLSCREENAPP`; seen with a borderless window, 2026-10-29).
  Killing lyr gave the work area back (2026-10-29).

## Placement

Every popup and panel the bar opens sits by one rule, `menu_panel::Place`, so
they line up alike (the owner's request, 2026-10-20).

## Compositor behaviour

Surprising, not bugs. Seen with `wlrctl` in nested compositors.

- **Hyprland 0.56** holds an exclusive keyboard on the panel while it is mapped
  and hands the panel every click, on the bar, a window or the desktop, at a
  position outside its surface. So a click outside never reaches what it was
  aimed at and closes the panel, and clicking another module closes the panel
  without opening the other. Taking the keyboard on demand was tried and
  reverted: with `follow_mouse` on, its default, focus moved to any window the
  pointer crossed and closed the panel with no click.
- **sway 1.12** also keeps the keyboard on the panel, but hands a click outside
  to what is under it, so only `Escape` and the module's own click close it.
  Crossing a window sends the panel a `leave` and at once an `enter`; a focus
  that comes back in the same batch is dropped. niri has not been tried.
- **A grabbing popup opened from a panel** (the audio menu's profile list) takes
  the keyboard from it on Hyprland 0.56.2.
- **Hyprland dismisses a grab popup opened while another grabs**
  (`xdg_popup.grab`), so a tray submenu closes the open popup before opening the
  next.
- A toast that appears under a still pointer gets no pointer enter from
  Hyprland, so it expires on time until the pointer moves.
- **sway keeps a moved layer surface's last frame** until the client draws
  again, so a test of a reload changes what is drawn too.

## Rendering

`lyr-core` builds lyr's own draw list, which tests assert on without a GPU, and
`lyr-render` translates it into crcbl's UI commands, so a crcbl API change
touches one translation rather than the layout code.

## Presenting

- **Frame gate.** A FIFO present to an output the compositor has turned off
  (hypridle's DPMS) can block the loop indefinitely, so lyr asks for the next
  frame before each present and presents only once it comes, which it does not
  for an output that is off. Seen with outputs off in nested Hyprland, sway and
  niri: the control socket answered at once and the bar did not spin.
- **One device for every surface.** NVIDIA's Wayland driver
  [crashes](known-issues.md#nvidias-wayland-driver-crashes-when-a-second-presenter-is-torn-down)
  when a second `Presenter` is torn down, so surfaces after the first open on
  the first's device, and one that device cannot present to gets its own.
- **D3D12 first on Windows** (the owner's choice, 2026-10-18). The bar is
  transparent, and only D3D12 gave a Win32 window per-pixel transparency then;
  crcbl 0.17.2 added it to Vulkan (`crcbl-vk`'s `composed.rs`), so
  [which comes first is open](backlog/vulkan-first-on-windows.md).
- **GPU choice** (the owner's rule): `CRCBL_ADAPTER`, else the adapter driving
  the bar's display when it is discrete, else the low-power one. The first
  surface opens on the GPU the last run saved, which on Vulkan loads only that
  driver.

## Text

- The configured family is found with `crcbl-font`, with the system's fallback
  faces after it for what it lacks (emoji in a notification). A missing family
  falls back to a monospace font and lyr logs which family was asked for, so
  empty boxes are never silent.
- No shaping: bar text is short left-to-right labels and Nerd Font private-use
  glyphs, which "Propo" draws at proportional widths without ligatures.
- crcbl's SVG support is a subset that refuses an SVG it cannot draw whole.

## Theme

The defaults are the dotfiles' `style.css` values (the bar) and swaync's
`style.css` (toasts and the panel), copied as they are, Tokyo Night mixed with
Catppuccin Mocha and all. The theme is a `[theme]` TOML table rather than
crcbl-ui's CSS. Both are [provisional choices](backlog/provisional-defaults.md).
