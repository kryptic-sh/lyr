# Testing and manual checks

Most of the bar is tested with no display and no GPU: `lyr-core` and
`lyr-config` hold no platform code. Sources run against fake D-Bus services
(peer-to-peer, or a private `dbus-daemon` where claiming a name matters),
Hyprland against fake sockets, windows on crcbl's headless shell, and one bar is
drawn on lavapipe and compared with a reference image (Linux only, since
rasterisation differs). CI also runs real sway and Hyprland. The ignored tests
that need a desktop are listed in
[CONTRIBUTING.md](../CONTRIBUTING.md#development); what only a person can check
is below.

Not covered: real Explorer and WindowServer behaviour, real GPU drivers, and any
real Mac hardware. [Gaps in the tests](backlog/test-gaps.md) is in the backlog.

## Manual checks

What automation cannot see: the real compositor, Explorer or WindowServer, real
hardware and real applications. Each check says what to do and what should
happen. When one is run, tick it with the date and what was seen; a failure gets
a [backlog](backlog/README.md) item.

### Linux (Hyprland, on the desktop)

- [ ] **Space reservation.** Maximise a window. It stops under the bar; after
      `lyr toggle` it takes the bar's space, and after another it gives it back.
- [ ] **Monitor hotplug.** Plug in a second monitor, then unplug it, a few
      times. A bar comes and goes with it, the other bar stays, and lyr keeps
      running.
- [ ] **Fractional scaling.** Set an output to 1.25 and then 1.5. The bar, a
      tooltip, the clock panel and a menu are sharp and whole at each.
- [ ] **Outputs turned off.** Let hypridle turn the outputs off for a minute.
      `lyr reload` answers at once meanwhile; when they come back the clock
      shows the current minute.
- [ ] **Tray applications.** With Steam, Teams, Discord and Spotify running:
      each shows its own icon (Steam's and Spotify's not yet seen), and a right
      click opens its menu; Teams' three-level menu opens and closes. The icons
      are sharp on an output scaled above 1, and an item that names its icon by
      a file path shows it.
- [ ] **Battery.** Unplug and plug in the charger. The battery module's icon and
      format follow, and the tooltip's time to empty or full.
- [ ] **Hybrid laptop wired to the discrete GPU.** With nothing set, the bar
      draws on the GPU driving its display, not the low-power one.
- [ ] **Wi-Fi.** From the Wi-Fi menu: join a network with its password, then
      Disconnect from it, then switch the radio off and on.
- [ ] **Bluetooth.** From the Bluetooth menu: pair a device (a confirmation and,
      with an older device, a PIN typed with an input method), connect,
      disconnect, rename it, then Forget it.
- [ ] **Audio.** In the audio menu: make another output the default, switch a
      device between two ports, and use a Bluetooth headset as the output.
      Restart PipeWire: the modules come back. With PulseAudio instead of
      PipeWire, the volume and mic modules work.
- [ ] **Power menu.** Lock, Sleep, Hibernate, Reboot and Power off each do what
      they say, where running them is fine.
- [ ] **Notifications as the daemon.** With no other daemon holding the name,
      real applications' notifications show as toasts and in the clock panel,
      with their images, actions and links. A right click on the bell toggles
      do-not-disturb.
- [ ] **Clock panel and tooltips.** A right click on the calendar switches to
      the month view and the panel resizes with it. A module's tooltip does not
      show over the menu its click opened.
- [ ] **Side bar.** With `position = "left"`: a tray menu opens level with its
      item; on Hyprland, labels wrap, a button's row takes clicks across the bar
      and a tray icon stays inside it.
- [ ] **Idle cost** ([targets](performance.md#targets)). Over five idle minutes,
      `lyr --stats` logs about three wake-ups and one present a minute, and
      `perf trace -s -p <pid>` agrees.
- [ ] **Log rotation.** A running bar moves `lyr.log` to `lyr.log.1` when it
      passes `log::MAX_BYTES`, and carries on in a new file.
- [ ] **Box sizes.** Beside a running waybar with the same settings, lyr's
      modules are the same size.
- [ ] **Time zone.** Change the system's zone. The clock shows the new zone's
      time within about a second.

### Linux (sway and niri)

- [ ] **sway on the desktop.** The bar reserves its space, the workspaces follow
      `swaymsg` switches and urgency, and the window title follows the focus.
- [ ] **niri on the desktop.** The same, and a click outside an open panel
      leaves it open while Escape closes it.

### Windows

- [ ] **Full screen.** Play a video full screen, or a game. The bar hides on
      that monitor and comes back after (seen with a borderless window only).
- [ ] **Battery.** On a laptop, unplug and plug in the charger; the module
      follows.
- [ ] **Wi-Fi.** On a machine with Wi-Fi: the menu lists networks, joins one,
      offers a new password after a wrong one, forgets one, and switches the
      radio (note whether it needs elevation).
- [ ] **Bluetooth.** With a working adapter: switch it on after lyr started,
      scan, pair (each pairing kind a device asks for), and Forget.
- [ ] **Audio.** The audio menu's Default button moves the default output; a
      Bluetooth headset is told apart as Bluetooth. Stop and start the Windows
      Audio service: the modules hide and come back.
- [ ] **Power menu.** Lock, Sleep, Hibernate, Log out, Reboot and Power off each
      do what they say.
- [ ] **Notification clicks.** A click on a UWP app's entry, and on one from a
      window Windows will not give the foreground to; the clock panel still
      lists the rest when one toast cannot be read.

### macOS

- [ ] **Placement.** The bar sits in the menu-bar strip, and overlaps windows
      unless the menu bar auto-hides.
- [ ] **Battery and Low Power Mode.** The battery module follows the charger;
      turning Low Power Mode on and off changes the power profile module.
- [ ] **Network.** On Wi-Fi: the network's name (after granting Location),
      signal and power.
- [ ] **Workspaces.** With AeroSpace and its `on-focus-changed` running
      `lyr event workspace`: the module follows switches, and a click switches.
- [ ] **Bluetooth.** Connecting and disconnecting a device updates the module
      (IOBluetooth's notifications on crcbl's AppKit run loop).
- [ ] **Audio.** The volume and mic modules follow the system; the audio menu
      lists devices and makes one the default.
- [ ] **Power menu.** Lock asks for the password afterwards (a setting of the
      Mac's); Sleep, Restart, Shut down and Log out do what they say.
- [ ] **Opacity on Metal.** With `theme.module_opacity` below 1, a module draws
      as one layer: its text does not show the box's background through itself
      (crcbl has not run opacity groups on Metal).
- [ ] **Settings in place of menus.** The Wi-Fi and Bluetooth menus open their
      System Settings panes.

## Driving lyr by hand

- A nested Hyprland can be clicked without touching the real desktop: `wlrctl`
  drives a virtual pointer in the compositor `WAYLAND_DISPLAY` names
  (`wlrctl pointer move -5000 -5000`, then `move X Y`, then
  `pointer click left`). `dbus-run-session` gives lyr a private bus to be the
  notification daemon on. Headless sway has no pointer on its seat.
- A niri nested on a hidden special workspace stalls without frame callbacks.
- Turning a nested sway's output back on hung that sway; it is the nesting.
- On Windows, keys injected with `SendKeys` carry no scancode, so crcbl names no
  key; use `keybd_event` with scancodes, adding `KEYEVENTF_EXTENDEDKEY` for the
  arrows.

## Audio against a real server

- PipeWire's stream-restore remembers a stream's mute and device per
  application, so a test that mutes or moves a probe stream changes what that
  application starts with next.
- Switching a card's profile and back within milliseconds can leave its nodes
  renamed with a `.2` suffix, which neither later switches nor the "off" profile
  undo (restarting WirePlumber did), so a live test waits for the old nodes to
  go.
- A private `pipewire` daemon that lyr follows through `PIPEWIRE_REMOTE` tests
  the reconnect without touching the session's own.
