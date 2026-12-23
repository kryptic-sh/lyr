# Modules

A module is a source that pushes state (`lyr-sources`, `lyr-wm`) and a view of
it (`lyr-core`). Behaviour follows the owner's waybar; where waybar's own
defaults decide it, they were read in waybar 0.15.0's source. This records the
platform limits and the places lyr differs on purpose.

## Platforms

"Settings" means a click opens the system's settings page instead, and "left
out" means the platform's defaults omit the module and a config naming it is
refused.

| Module         | Linux                 | Windows                                | macOS                           |
| -------------- | --------------------- | -------------------------------------- | ------------------------------- |
| Workspaces     | Hyprland, sway, niri  | left out ([why](#windows-left-out))    | AeroSpace only                  |
| Window title   | Hyprland, sway, niri  | foreground window                      | AeroSpace only                  |
| Power menu     | logind                | Win32                                  | no hibernate                    |
| Battery        | UPower                | power notifications                    | IOKit                           |
| Power profile  | power-profiles-daemon | shown; a click opens Settings          | Low Power Mode, shown only      |
| Network        | NetworkManager        | IP Helper and WLAN                     | Wi-Fi name needs Location       |
| Bluetooth      | BlueZ                 | no device battery                      | no device battery               |
| Tray           | StatusNotifierItem    | left out                               | left out                        |
| Volume, mic    | crcbl's mixer         | crcbl's mixer                          | CoreAudio                       |
| Notifications  | lyr is the daemon     | [Windows' own](notifications.md)       | left out: no API                |
| Wi-Fi menu     | NetworkManager        | native                                 | Settings                        |
| Bluetooth menu | BlueZ                 | power, scan, pair; connect in Settings | Settings                        |
| Audio menu     | yes                   | no cards, no moving a stream           | devices only: no per-app volume |

## Workspaces

Every backend produces the same state, pushed and never polled. It is modelled
on waybar's `hyprland/workspaces` with `all-outputs`; urgency colouring
(`theme.workspace_urgent`) and scrolling (`workspaces.scroll`) are off by
default, as the dotfiles' bar has neither. With no backend the module logs why
and is left out, rather than showing an empty zone that looks like it works.

### Linux

`Compositor` picks Hyprland, sway or niri by their environment variables. Other
compositors leave the workspace and window modules out. There is no trait: the
set is closed, so it is an enum.

- **Hyprland:** its formats were read at v0.56.2, and 0.57's string-addressed
  workspaces are handled too (`lyr_wm::hyprland`). From 0.57 only the Lua config
  exists, where `dispatch workspace N` is a parse error, so lyr sends the Lua
  form; which dialect a session runs is asked of Hyprland (`j/status`), and a
  Hyprland without that command predates Lua.
- **sway:** its i3 IPC, read at sway 1.12. A workspace name it could read as
  something else (a quote, a backslash, a `$`, a keyword) is not sent.
- **niri:** its socket, read at niri v26.04; workspaces are switched by id, so
  no name is quoted.

### Windows: left out

Switching desktops needs the undocumented `IVirtualDesktopManagerInternal` COM
interfaces, whose IIDs change with Windows builds; a wrong one calls through the
wrong vtable rather than failing, and the development machine's Insider build
26300 is in no public IID table. **Declined by the owner (2026-10-22).**
komorebi's or GlazeWM's IPC is the way back in if the owner uses one of them
(the dotfiles configure neither).

### macOS: AeroSpace only

macOS has no public API for Spaces, and the private ones need SIP partly
disabled to switch, so without AeroSpace the module is left out
([a provisional choice](backlog/provisional-defaults.md)). AeroSpace pushes
nothing to a bar, so its config says when to read again:

```toml
on-focus-changed = ['exec-and-forget lyr event workspace']
```

A window's title changing alone runs nothing, so the window module can lag until
the next focus change.

## Power and battery

- The battery module hides on a machine with no battery, and so does Bluetooth
  with no controller, where waybar shows its on icon
  ([provisional](backlog/provisional-defaults.md)).
- A battery on mains that is neither charging nor discharging shows
  `format_plugged`, full or held below full, where waybar shows a full one as if
  on battery (the owner's request, 2026-10-21).
- Windows reports no power draw (shown as 0 W, as waybar shows a missing one)
  and no time to full.
- **Windows' power mode is not switched.** The only way is the undocumented
  `PowerSetActiveOverlayScheme`, bound by neither `windows-sys` nor `windows`; a
  per-build table would refuse on the development machine's Insider build, so it
  could not be seen working. **Declined by the owner (2026-10-22)** in favour of
  opening Settings' Power page.
- macOS' Low Power Mode needs `pmset` as root to set, so lyr only shows it
  ([its click does nothing yet](backlog/small-platform-bugs.md)).

## Network

NetworkManager is what the dotfiles use, and the Wi-Fi menu needs it; a machine
without it has no network module
([an open question](backlog/network-without-networkmanager.md)). On macOS the
signal is re-read only when the link changes, since no notification follows it.

## Audio

Audio control belongs in crcbl, as one seam for Linux, Windows and macOS (the
owner's decision, 2026-10-22, over `libpulse-binding` or native PipeWire in
lyr). Its implementation is to need no other program or C client library
installed: `crcbl-mixer` speaks PipeWire's protocol, else PulseAudio's, both
written in Rust, and WASAPI on Windows. Linux and Windows are on it; macOS
[waits for it](backlog/macos-audio-on-crcbl-mixer.md).

- A step stops at the menu's maximum, 150 % on Linux (where `pavucontrol`'s
  slider ends) and 100 % on Windows and macOS, which have no boost. `pactl`,
  which lyr used before, had no ceiling.
- Card profiles list in the server's order: the mixer reports no priority.
- `volume.mute_links_mic` (off by default, since waybar's click mutes the output
  alone) mutes the mic with the output and gives it its earlier state back
  ([provisional](backlog/provisional-defaults.md)).
- waybar draws volume and mic from one module, so its mic tooltip names the
  sink; lyr's names the source.
- A wheel step follows Windows' reversed-scrolling setting, which Windows
  applies before any program sees the event.

## Tray

- lyr serves the watcher only when no other process does (waybar replaces one),
  and is a host either way. DBusMenu is what Steam and Teams use; an item that
  names a menu it does not serve gets `ContextMenu`.
- Items are drawn in the watcher's order. waybar 0.15.0 draws them as their
  properties finish loading, so the two can differ.
- Icons follow waybar's order, and waybar master for the overlay icon and
  `AttentionMovieName`, which 0.15.0 draws neither of. A pixmap is the one
  nearest the drawn size (waybar takes the largest). A name is looked up in the
  theme GTK's `settings.ini` names, else GNOME's through the desktop portal.
- Wayland gives a window no place on the screen, so `Activate` and `ContextMenu`
  get the point under the button on the bar.
- **Windows and macOS have no tray.** Explorer owns Windows' notification area
  and macOS has no API for menu extras. Reading Explorer's toolbar is
  [not done](backlog/provisional-defaults.md): fragile, and broken by taskbar
  updates. The OS tray has to stay visible while lyr runs.

## Window title

waybar's `hyprland/window`, not in the default layout, as the owner's bar has
none. Its `rewrite`, `separate-outputs` and app icon are
[not carried](backlog/window-module-rewrite-and-separate-outputs.md).
