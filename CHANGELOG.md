# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.1] - 2026-12-28

### Security

- Another local program could cut a part of lyr off from D-Bus with one message,
  on systems whose bus passes on header fields it doesn't know (dbus-broker
  does): the tray, notifications, media controls, network, Bluetooth or battery,
  for example, then stopped working until lyr was restarted. `zbus` is updated
  to 6.9.0, which ignores such fields (RUSTSEC-2026-0724).

## [0.8.0] - 2026-12-23

### Added

- `lyr --completions <SHELL>` prints a completion script (bash, zsh, fish,
  powershell or elvish), `lyr --man` the man page, and `lyr --man-dir <DIR>`
  writes `lyr.1` and a page for each command (`lyr-reload.1`, `lyr-panel.1` and
  the rest) into an existing directory. All three need no display, config or
  running bar.

### Changed

- The AUR and Homebrew packages install the man pages and the bash, zsh and fish
  completions, and the Scoop package says how to enable the PowerShell ones.
- **A prerelease tag no longer publishes to the AUR, the Homebrew tap or the
  Scoop bucket.** makepkg rejects a hyphenated version, and the stable tap and
  bucket should not hold a prerelease. The GitHub Release and crates.io are
  unchanged.
- **A GitHub release's notes are now the changelog's section for its tag**, in
  place of GitHub's generated notes (a compare link, and the merged pull
  requests where there were any).
- **The AUR package's maintainer is now `mxaddict <mxaddict@kryptic.sh>`**, in
  place of `kryptic.sh <hello at kryptic dot sh>`. The AUR repository's
  `LICENSE`, which covers its package sources (the `PKGBUILD`), is now the 0BSD
  license Arch's RFC 40 puts them under, not a copy of lyr's MIT license; lyr
  itself is still MIT.
- **One description everywhere:** crates.io (`lyr-bin`), the Homebrew formula,
  the Scoop manifest and `lyr --help` now all say "Desktop status bar for Linux
  (Wayland), Windows and macOS", and the AUR package says the same followed by
  "(binary release)", all taken from `lyr-bin`'s `Cargo.toml`, in place of the
  wording each had.
- **Every crate on crates.io now ships the MIT `LICENSE` text** beside its
  sources.

### Removed

- **Intel macOS (`x86_64-apple-darwin`) is no longer built or published.** From
  this release there is no Intel macOS archive on the GitHub Release, and the
  Homebrew formula installs on Apple silicon only. On an Intel Mac, the 0.7.1
  archive stays available, or try `cargo install --locked lyr-bin` (Rust 1.98 or
  later), which builds from source; CI no longer builds for Intel, so nothing
  checks that it works there.

## [0.7.1] - 2026-12-09

### Changed

- Built on zbus 6.6.0 (from 6.5.0), jiff 1.1.1 (from 1.0.3) and serde_json
  1.0.157 (from 1.0.154, addressing RUSTSEC-2026-0649, RUSTSEC-2026-0650 and
  RUSTSEC-2026-0659).

### Fixed

- On Linux, lyr now exits cleanly when the Wayland compositor disconnects or
  ends its session — including while all bars are hidden with `lyr toggle` — and
  removes its control socket (`lyr.sock`) on shutdown, so logging back in starts
  a new lyr instead of failing as already running.
- `lyr-wm`'s Hyprland backend now handles Hyprland 0.57's string-addressed named
  workspaces in both JSON snapshots (`j/workspaces`, `j/activeworkspace`,
  `j/clients`, where `id` is omitted in favour of `address` and `type`) and
  `.socket2.sock` workspace events (`workspacev2`, `createworkspacev2`,
  `destroyworkspacev2`, `renameworkspace`, `focusedmonv2`, `moveworkspacev2`,
  `movewindowv2`), while keeping compatibility with Hyprland 0.56 and earlier.

## [0.7.0] - 2026-11-29

### Breaking

- For users of the library crates: `lyr_config::Position` gains `Left` and
  `Right`, `lyr_config::Bar` the `width` field, and `lyr_core::draw::Bar` the
  `orientation` field, so an exhaustive match on `Position` needs the new arms.
  The `View` of `lyr_core::audio`, `battery`, `bluetooth`, `network` and
  `power_profile` gains the `compact` field.
- The clock and calendar are built on jiff instead of chrono, which is
  unmaintained (RUSTSEC-2026-0543). `clock.format` keeps its strftime codes,
  with `%c`, `%x`, `%X` and `%r` printed as before, but a few change: `%+` and
  `%v` are no longer accepted (the config says so when it loads; write
  `%Y-%m-%dT%H:%M:%S%.f%:z` and `%e-%b-%Y`), `%Z` prints the zone's abbreviation
  (`PST`) rather than its offset, and `%f` prints the fraction of a second
  without trailing zeros. For users of the library crates: `lyr_core::clock`
  takes a `jiff::ZonedDateTime` and `lyr_core::calendar` a `jiff::civil::Date`
  and `Weekday`, with `month` taking `i16` and `i8` and `Week::days` holding
  `i8`.
- For users of the library crates: `lyr_core::bluetooth_menu::draw` takes a
  `Shown` in place of the adapter, devices and header, and `Header` gains
  `Failed`, so an exhaustive match on it needs the new arm.
- For users of the library crates: `lyr_core::centre::Shown` gains `dnd_switch`,
  which says whether the do-not-disturb row is drawn.

### Added

- A bar on the left or right edge: `[bar] position = "left"` or `"right"` runs
  the bar down that side of each output, reserving its width (an AppBar on
  Windows, an exclusive zone on Wayland). The new `[bar] width` sets a side
  bar's width, as `height` sets a top or bottom bar's, and defaults to 140, wide
  enough for the default clock's date and time on a line each. Zones run top to
  bottom with the centre centred; each module is one line of text tall, its text
  level and centred. A label too wide for one line wraps at its spaces, each
  line centred and the box a line taller for each; where a word is still too
  wide, the label shows its compact form, or else each line too wide is cut with
  an ellipsis. The workspaces and tray stack one button a row, the whole row the
  button's to click, a name too wide cut with an ellipsis and a tray picture too
  wide shrunk to the bar; a separator lies across the bar. The volume, mic,
  battery, network, Bluetooth and power-profile modules have a compact form: the
  icon alone wherever the format shows `{icon}` beside more (the mic has no
  icon), or, for a format with no `{icon}`, the glyph written before its first
  value (the mic its microphone, a muted volume its muted speaker). Text that
  holds a letter or digit (`BAT {capacity}%`) is not taken for a glyph, since it
  says nothing without its value. Menus open beside a side bar, away from its
  edge: the clock panel and the Wi-Fi, Bluetooth and audio menus a gap past the
  bar, level with their module and moved up to stay on the output, the power
  menu and tooltips to its right or left, and a tray item's menu level with the
  item clicked. A reload moves the bars between any two edges in place, closing
  any menu, panel or tooltip open beside them; until a moved bar's new size
  arrives it is hit-tested over nothing, so a click or hover then does not land
  on a module laid out for the old edge. `lyr import-waybar` carries a side
  bar's `position` and its `width`, and lists its `height` (in waybar, the bar's
  length) as not carried, as it does a top or bottom bar's `width`. For users of
  the library crates: `lyr_config::Format` gains `lead`, and
  `lyr_render::surface::Surface` gains `awaits_size`.
- On Windows, the clock panel lists Windows' own notifications under the
  calendar, polled through crcbl-notify once Windows' notification-access
  privacy setting allows it. A notification Windows cannot describe is left out,
  and how many were left out is logged. Clear All, an entry's close button and a
  middle click dismiss them in Windows too, as does `lyr clear`. A click on an
  entry brings a window of the sender's forward, found by its program's name
  against the sender's AppUserModelID and name, or starts the sender through the
  Start menu's Applications folder when it has no window; it cannot open what
  the toast itself would, since Windows lets no other program activate a toast.
  The notifications module's bell shows whether any are waiting. There is no
  do-not-disturb row: lyr cannot reach Windows' own. For users of the library
  crates: `lyr_core::notifications` gains `Mirror`, which keeps a `Store` in
  step with snapshots of another program's notifications, and `lyr-sources`
  gains `notifications::windows` and `window::windows::focus`.
- A button in the Bluetooth, Wi-Fi and audio menus shows pushed in while the
  pointer holds it down: its fill darkens until the button is let go, so a click
  shows it landed. A slider being dragged does not. For users of the library
  crates: `lyr_core::menu` gains `pressed` and `PRESSED_SHADE`.
- The Bluetooth menu's device buttons are icons (link, unlink, handshake,
  shield, pencil, gear and trash, from the bar's Nerd Font), each a square a row
  tall. While what a click asked is carried out, until BlueZ (or Windows, for a
  pairing) answers, its icon is a spinner in the same square, so the menu keeps
  its size, and that device's buttons wait. A failure shows in red at the top of
  the menu until OK, naming the device and BlueZ's reason ("Connecting Buds
  failed: …"), or, with the menu closed, as a notification on Linux and in the
  log on Windows; before, it was only logged. For users of the library crates:
  `lyr_core::menu` gains `icon_button`.
- Each of the Bluetooth menu's icon buttons names itself in a tooltip
  ("Connect", "Forget", …) when the pointer rests on it, timed as the bar's
  tooltips are: 500 ms, quicker when moving from one to the next, hidden by a
  click. For users of the library crates: `lyr_core::bluetooth_menu::Target`
  gains `tooltip`.

### Changed

- On a top or bottom bar, the volume, mic, battery, network, Bluetooth and
  power-profile modules, where zones meet and their whole label does not fit,
  now show their compact form (described under the side bar, above) instead of
  being dropped.
- The Bluetooth menu's on/off switch is labelled "Bluetooth", not "Power", as
  the Wi-Fi menu's is labelled "Wi-Fi". While Bluetooth is off the menu shows
  only that switch and "Bluetooth is off", hiding the other switches and the
  devices, as the Wi-Fi menu does.
- A time zone change shows on the clock at the next tick on every platform, and
  at once on Linux when timedate1 reports it, rather than after a second.
- Built on crcbl 0.22.0 (from 0.17.1). On Wayland, a menu or panel that changes
  size shows its next frame at the new size, where Hyprland used to stretch the
  old frame into it for a moment (a shrinking menu's rows squeezed). The bar's
  system fonts are now memory-mapped instead of copied onto the heap wherever
  crcbl allows it. On Linux, a PNG, JPEG or WebP picture with an EXIF
  orientation (a player's album art, a notification's image, a tray icon) is
  shown turned upright, as an image viewer shows it, rather than as stored. For
  users of the library crates: `lyr_shell::bars::Bars` takes a
  `crcbl_shell::Shell`, so callers move to crcbl-shell 0.22 with it.
- Built on hjkl 0.46.0 (from 0.44.0) for `hjkl-config` and `hjkl-xdg`. hjkl's
  changes are in its editor and terminal layer, so the config and path crates
  behave as before.
- Built on zbus 6.5.0 (from 6.2.1) and toml 1.2.3 (from 1.2.0). Some malformed
  config files, and keys nested past toml's recursion limit, are now refused
  with an error where toml's parser used to overflow lyr's stack.

### Fixed

- On a short output, the clock panel opens on the month rather than the year
  when the year's calendar would leave the notification centre too little room
  for its own title and Do Not Disturb row (as on a 720-tall output under a top
  bar, where the centre was one row high). A right click still switches to the
  year.
- `[bar] output` matches an output by its connector (`DP-2`, `HDMI-A-1`) as well
  as by the name the window system shows, which on some backends is the
  monitor's model or a made-up `wl-output-N`, so a connector name now picks the
  output wherever the window system reports one.
- A module's tooltip no longer shows over the menu or panel its click opened
  (Network's over the Wi-Fi menu, the clock's over the clock panel, a tray
  item's over its menu, and so on). Once it closes, the tooltip stays hidden as
  after any click, until the pointer moves to another target.
- On Linux, answering a pairing question in the Bluetooth menu (a confirmation
  or a PIN) reaches BlueZ at once. Before, the answer waited behind the pairing
  that asked it, so BlueZ gave up and the pairing failed though it was answered.

## [0.6.0] - 2026-11-04

### Breaking

- For users of the library crates: `lyr_config::Module` gains `Custom(usize)`
  and `lyr_config::Config` the `custom` field, and `lyr_core::control::Request`
  gains `Signal(u32)`, so an exhaustive match on either enum needs the new arm.

### Added

- Custom modules, waybar's `custom/<name>`: a zone names `custom/<name>`, and
  the `[custom.<name>]` table takes `exec`, `exec_if`, `return_type` (i3blocks
  lines, or `"json"` with `text`, `alt`, `tooltip`, `class` and `percentage`),
  `interval` (seconds or `"once"`), `restart_interval` for a continuous script,
  `signal`, `format` (`{text}`/`{}`, `{alt}`, `{percentage}`, `{icon}`),
  `icons`, `hide_empty_text`, `exec_on_event`, `max_length`, `min_length`,
  `align`, `tooltip`, `tooltip_format`, `escape`, `on_update`, `[…on]` bindings,
  and `colours`, a label colour per script class in place of waybar's CSS. A
  module without `exec` shows its format. Each bar runs its own script with
  `WAYBAR_OUTPUT_NAME` and `LYR_OUTPUT_NAME` set, and its whole process tree
  stops on `lyr reload` and on quit (a process group on Unix, a Job Object on
  Windows). Pango markup in a script's text shows as plain text.
- `lyr signal <N>` runs every custom module whose `signal` is N again, on every
  platform, where waybar takes `SIGRTMIN+N`.
- `lyr import-waybar` carries `custom/<name>` modules with their keys; ones lyr
  refuses, such as `rotate` and `menu`, are listed at the top.

### Changed

- On Windows, built on windows-rs 0.100's crates (`windows-core`,
  `windows-collections`, `windows-future`) in place of the `windows` 0.62 crate:
  the Bluetooth source's WinRT bindings are generated by `windows-bindgen` and
  checked in. Its watchers' and pairing's event handlers are now removed when
  they stop, rather than left registered.
- Built on crcbl 0.17.1 (from 0.15.0), zbus 6.2.1 (from 6.1.0) and toml 1.2.0
  (from 1.1.8). 0.5.2, which first moved to crcbl 0.16.0, was never tagged or
  released; its change is part of this release.

### Fixed

- Scoop installs the bar's font: the manifest depends on
  `nerd-fonts/Hack-NF-Propo`, so the default config's icons no longer draw as
  empty boxes in a monospace fallback on Windows. Scoop needs the `nerd-fonts`
  bucket added (`scoop bucket add nerd-fonts`) and says so when it is not.

## [0.5.1] - 2026-11-02

### Changed

- Built on hjkl 0.44.0 (from 0.43.4) for `hjkl-config` and `hjkl-xdg`; their
  behaviour is unchanged, since 0.44.0's breaking changes are in hjkl's editor
  crates.

## [0.5.0] - 2026-11-01

### Breaking

- `lyr-core`: `draw::Bar`'s zones hold `draw::Entry` values, a module or a
  spacer or separator, instead of `draw::Module`s; `Entry::from` wraps a module.
- `lyr-core`: `toast::stack::Stack::closed` takes the time it closed, and
  `Stack::draw` and `Stack::next_label_change` no longer take the store: the
  stack keeps what each toast shows, to draw it while it leaves. New:
  `Stack::settle`, `Stack::moving` and `toast::stack::ANIMATION`.
- New public fields, which a struct literal must now set:
  `lyr_core::notifications::Incoming::progress` and `synchronous`,
  `lyr_config::Volume::mute_links_mic`, and `lyr_config::Theme::toast_progress`
  and `toast_progress_critical`.
- `lyr-render`: `fonts::Loaded` holds the family's other faces as
  `fonts::Styles` (`bold`, `italic`, `bold_italic`) in place of `faces`, and has
  no `unreadable` list, since those faces are read on first use; `Text` takes
  them with `with_styles` in place of `with_faces`.

### Added

- On Hyprland, sway and niri, a click on a notification's body focuses the
  window of the application that sent it, switching to the workspace it is on,
  whether or not the notification has a `default` action. The window is matched
  by the `desktop-entry` hint or the application's name. New in `lyr-wm`:
  `Compositor::focus_app`, the backends' `focus_app`, `app::is_app`,
  `hyprland::focus_window_request`, `sway::focus_window_command` and
  `sway::app_window`, and `niri::focus_window_request` and
  `niri::WINDOWS_REQUEST`.
- A click on a notification's action, in a toast or in the clock panel, sends
  the application an xdg-activation token (`ActivationToken`, just before
  `ActionInvoked`), so under Wayland the window it raises can take focus.
- A media player's art sent as a `data:` URL (`mpris:artUrl` of
  `data:image/png;base64,…`, as some browsers and players send it) is shown, its
  media type picking the decoder; before, only `file://` art was read and such a
  player showed its desktop entry's icon.
- `volume.mute_links_mic` (off by default): the volume module's `toggle_mute`
  mutes the mic with the output, and unmuting the output gives the mic back the
  state it had, so a mic that was already muted stays muted.
- Each bar frame logs at `debug` (`RUST_LOG=info,lyr::stats=debug`) how long
  after the wake-up that changed it it was presented.
- A notification's `value` hint (0 – 100) is drawn as a progress bar under its
  text, as swaync draws it: `theme.toast_progress`, or
  `theme.toast_progress_critical` on a critical notification.
- A notification with the `synchronous` hint (or `private-synchronous`,
  `x-canonical-private-synchronous`) replaces a held one with the same value in
  place, as swaync does, so a volume or brightness notice sent on each change
  shows once; the three names are among the daemon's capabilities.
- The clock panel's notification centre takes the keyboard as swaync's does: the
  arrow keys move an outline through its controls, `Enter` acts on the outlined
  one and `Delete` dismisses its notification.
- Toasts come and go as swaync 0.12.6's do: over 400 ms, eased, an arriving
  toast's place grows as it slides in from the right and fades in, and a leaving
  one's shrinks as it fades out. The panel keeps one size meanwhile and draws
  frames only while a toast moves.
- An open tray menu follows its app's changes (DBusMenu's `LayoutUpdated` and
  `ItemsPropertiesUpdated`): it is read again and shown in the same popup,
  resized in place where the compositor can, on the same submenu.
- Where GTK's `settings.ini` names no icon theme, as on GNOME, icons come from
  the theme GNOME keeps in GSettings, read through the desktop portal, rather
  than from `hicolor` alone.
- WebP pictures: a media player's art, an icon, a notification's image. An SVG
  icon with text (a tray badge, say) is drawn in the system's fonts rather than
  refused for the next icon source.
- On Windows the bar hides while a full-screen app (a game, a video) is open on
  its monitor, and comes back when it closes, keeping its edge reserved.

### Changed

- Invoking a notification's action from the clock panel (a button, or a click on
  a notification with a default action) closes the panel, as swaync's
  `hide-on-action` does.
- Windows: the `workspaces` module is refused in a config, as the tray is, and
  is gone from the default layout's centre. It was accepted and drew nothing,
  since Windows has no workspaces lyr reads.
- Opening a panel or popup (the clock panel, a menu, the power menu, a tray
  menu) closes any other one lyr has open, by click or by `lyr panel`, rather
  than leaving that to the compositor taking the old one's keyboard away.
- The bar font's bold, italic and bold italic faces are read the first time text
  in that style is drawn, not at start, and only the face for that style: with
  the default Hack Nerd Font Propo, lyr starts with about 10 MB less resident
  memory. A face that cannot be read is logged then, and its text falls back to
  the system's fallback fonts.
- On Linux with glibc, the heap's free pages go back to the system when the last
  open panel, menu or toast closes (`malloc_trim`). The clock panel and the
  audio menu had left the bar about 7 MB larger after they closed.
- On Linux with glibc, lyr fixes the allocator's thresholds at start
  (`mallopt`), so a large buffer it frees goes back to the system at once. glibc
  otherwise raises them after each large free and keeps later large buffers in a
  thread's heap for good: five notifications with a wallpaper as their image
  left the bar at 59 MB, against 31 MB now.
- A picture file (a notification's image or icon, a player's art) larger than
  twice the largest picture lyr decodes is no longer read: such a file holds a
  picture over 1024 pixels a side, which was read whole only to be refused, so a
  wallpaper sent as a notification's image no longer briefly costs its size in
  memory.
- Built on crcbl 0.15.0 (from 0.12.1). A system fallback font is read whole only
  once it maps a character the bar draws, found from its character map alone
  (crcbl 0.13.0). On Windows without the bar font, where every icon falls back,
  lyr had read all six system fallbacks at start: it now starts with 76 MB of
  private memory, against 157 MB, and reads 5.4 MB of files, against 63 MB.

### Fixed

- A time zone change made within a second of the bar's last draw showed in the
  clock only at the next minute; the clock is now drawn again just over a second
  after the change.
- A panel that grew (a toast arriving, the audio menu changing tab, a menu's
  list getting longer) showed one frame of its new content cut off at the old
  size before the right one. It now draws nothing until the new size arrives; so
  do the bars when `lyr reload` changes their height.
- `lyr panel` with outputs of different widths could lay a panel out for another
  output's width and open it partly off screen. It now opens on the focused
  output, under that output's module, and a panel opened by a click opens on the
  clicked bar's output.
- A layout's `"separator"` and `{ spacer = N }` entries were accepted and drew
  nothing. A separator now draws a thin rule in the module border's colour and
  width, and a spacer leaves a gap of N logical pixels.

## [0.4.0] - 2026-10-28

### Breaking

- `lyr-core`: `toast::wrap` is gone. `toast::draw`, `toast::stack::Stack::draw`
  and `centre::draw` take a `&toast::LayOut` after `measure`, which lays a
  notification body's spans out into lines of `toast::Placed` stretches;
  `lyr_render::text::Text::lay_out` is the renderer's. `lyr-core` no longer
  depends on `crcbl-ui`.

### Added

- lyr remembers the GPU it ran on, in `gpu-choice` under its state directory
  (`~/.local/state/lyr/`), and opens on it at the next start. On Vulkan it then
  loads that GPU's driver alone, so a hybrid laptop's other driver (such as
  NVIDIA's beside Intel's) is not loaded at all. A saved GPU that no longer fits
  is replaced; `CRCBL_ADAPTER` still wins over it. With crcbl 0.12.1 the first
  start, too, loads only the driver of the GPU driving the display, so it no
  longer holds the NVIDIA device open on an Intel-driven laptop, and reaches its
  first frame in about a quarter of the time (408 to 94 ms there).

### Changed

- Built on crcbl 0.12.1 (from 0.11.0).
- The system's fallback fonts (for emoji, CJK and other characters the bar's
  font lacks) are read when text first needs one, not all at start. With crcbl
  0.12.1 the bar went from 124 MB resident to 43 MB on a laptop with 17 fallback
  faces. A fallback font that cannot be read is now logged when it is first
  needed, by crcbl, rather than at start.

### Fixed

- A menu that changes size (the audio menu between its tabs, the Wi-Fi and
  Bluetooth menus as their lists change) no longer shows its content squeezed
  into the new size for a moment (crcbl 0.12.1).
- A notification body's bold, italic, underlined and linked stretches are laid
  out together as one paragraph (crcbl 0.12.1's `RichLayout`): a link's
  underline starts at its first letter rather than at the space before it, and a
  space before bold text is no longer drawn bold. Spaces are kept as written
  rather than collapsed to one, and a word too long for the toast is broken
  across lines rather than cut at its edge.

## [0.3.0] - 2026-10-26

### Breaking

- For the library crates: `lyr_core::media::Player` gains `art` (a
  `media::Artwork`) and its `artist` is now `subtitle`, and
  `lyr_sources::mpris::linux::read` takes the art cache (`mpris::linux::Art`),
  and `lyr_core::tray::Item` gains `attention_movie_name`, `overlay_icon_name`
  and `overlay_icon_pixmap`.

### Added

- The clock panel's media player cards draw the player's art (`mpris:artUrl`)
  left of the title, at the dotfiles' 100 px. Art is read from `file://` URLs
  only; lyr fetches nothing over the network. A player with no art shows the
  icon of its desktop entry (`DesktopEntry`), else `audio-x-generic-symbolic`,
  as swaync does; a symbolic icon is drawn in the panel's text colour.
- A media player card's title falls back to the player's desktop entry name,
  else "Media Player", as swaync's does.
- A picture file with no extension (as browsers write a player's art) is read as
  PNG or JPEG by its contents.
- Tray items draw their overlay icon (`OverlayIconName` or `OverlayIconPixmap`)
  in the bottom right corner of their icon, and an item that needs attention
  falls back to its `AttentionMovieName` as a still icon, as waybar's master
  does.

### Changed

- A media player card's second line is the first artist and the album ("artist -
  album"), as swaync shows it, where it was every artist; it is left out when
  there is neither, centring the title.

## [0.2.0] - 2026-10-26

### Breaking

- For the library crates: `lyr_core::toast::draw` returns its action buttons and
  links as `toast::Area`s, `lyr_core::markup::Style::link` is the link's index
  (`Option<u32>`), `lyr_core::draw::Content::Buttons` takes a `padding`,
  `lyr_core::notifications::Incoming` gains `icon` and `image`, and
  `lyr_sources::notifications::linux::Daemon` is built with `Daemon::new`.

### Added

- Notification toasts and the notification centre draw the notification's image
  (`image-data`, `image-path` or `icon_data`) and the app's icon, laid out as
  swaync draws them with the dotfiles' style. The app's icon is `app_icon`, else
  the icon of the app's desktop entry (found by the `desktop-entry` hint or the
  app's name). Pictures may be PNG, JPEG, SVG or XPM. lyr now advertises
  `icon-static`.
- A click on a link in a notification opens it in the browser through
  `xdg-open`, for `http` and `https` links only; other schemes are not opened.
  The toast stays up. lyr now advertises `body-hyperlinks`.

### Changed

- Built on crcbl 0.11.0 (from 0.9.0). Icon theme lookups are faster and take the
  icon nearest the size drawn.
- Dependencies at their latest releases: `hjkl-config` and `hjkl-xdg` 0.43,
  `tokio` 1.54, `zbus` 6.1, `interprocess` 2.4.7. `windows-core` and
  `windows-collections` stay at the versions `windows` 0.62 (its latest) is
  built on, since 0.100 of either alone would split the Windows types in two.

### Fixed

- The tray's icons are `[tray] spacing` apart, as waybar's are. They also took
  the workspace buttons' `workspace_padding_x` on each side, which put the
  default 10 px spacing at 30 px.

## [0.1.0] - 2026-10-26

### Added

- Release builds for Linux (x86_64 and aarch64, glibc 2.28+), macOS 11+ (Apple
  silicon and Intel) and Windows (x86_64) on GitHub Releases, published as
  `lyr-bin` on the AUR and crates.io (the binary is `lyr`; the crates.io name
  `lyr` is another project's), `lyr` in the `kryptic-sh/tap` Homebrew tap, and
  `lyr` in the `kryptic-sh` Scoop bucket.
- `lyr` with no command runs the bar: one transparent bar along the top of every
  output (a layer-shell panel on Wayland, an appbar on Windows), drawn through
  crcbl, with the power button and the clock module, and on Linux the battery
  (from UPower), the power profile (from power-profiles-daemon; a click cycles
  it), the network (from NetworkManager: the interface with the default route,
  its address and, on Wi-Fi, the network's name and signal), Bluetooth (from
  BlueZ, with a connected device's battery) and the workspaces, from Hyprland,
  sway or niri, whichever the session runs under. The other modules are not
  drawn yet.
- Each bar, menu, panel and toast presents only when the window system asks for
  its next frame (crcbl 0.7.0's frame gate), so an output the compositor has
  turned off cannot block the bar.
- Every bar, menu, panel and toast draws on one GPU device (crcbl 0.9.0's
  `SharedGpu`) instead of a device each, so removing a monitor no longer crashes
  NVIDIA's Wayland driver.
- The toast stack, the menus and, on a reload that changes `[bar]`, the bars
  change size and place in place (crcbl 0.7.0's `set_panel`) instead of closing
  and reopening their windows.
- A toast's body wraps where Unicode's line breaking rules allow (UAX #14,
  through crcbl-ui's `font::breaks`): after a hyphen and between ideographs as
  well as at spaces, and at every kind of line break.
- On Windows the notifications module shows a bell, and either click opens
  Windows' notification centre.
- On Windows the Bluetooth menu switches the radio, scans, pairs (asking for a
  confirmation or PIN in the menu) and forgets devices; a paired device's
  Settings button opens Settings, where Windows connects it. Without an adapter
  the menu opens Settings' Bluetooth page, and the Wi-Fi menu its network page
  without a wireless interface.
- On Windows the audio menu lists the playing and recording programs and the
  output and input devices, each with mute, a volume slider and steps; a
  device's Default button makes it the default. A right click on the volume or
  mic module, or `lyr panel audio`, opens it. Windows' volume, mic and audio
  menu read through crcbl's mixer (`crcbl-mixer`), as Linux's do, and hide while
  the audio service is away, coming back when it restarts.
- On Linux the volume and mic modules show the default output and input through
  crcbl's mixer (`crcbl-mixer`), which speaks PipeWire's own protocol, or
  PulseAudio's where PipeWire is not running, so nothing beside the sound server
  needs installing; they update as they change, hide while the sound server is
  away and come back when it restarts, a click mutes and a scroll steps the
  volume, up to 150 %.
- On Linux the audio menu lists the playing and recording streams and the output
  and input devices through crcbl's mixer, each with mute, a slider to 150 %
  (wiremix's scale) and steps, a device's Default button makes it the default, a
  stream's device button opens a dropdown of the devices to move it to, and a
  Configuration tab chooses a sound card's profile and a device's port from
  dropdowns; a right click on the volume or mic module, or `lyr panel audio`,
  opens it.
- On Windows the volume and mic modules show the default output and input, their
  level and mute, updated as they change, and their click and scroll bindings
  mute and step them; an output on Bluetooth (by its device's bus) takes the
  volume module's Bluetooth format.
- On Windows the power-profile module shows Windows' power mode (Best power
  efficiency, Balanced, Best performance and the rest), updated when it changes;
  a click opens Settings' Power page, where Windows switches it.
- On Windows the network module shows the interface with the default route, its
  address and, on Wi-Fi, the network's name and signal, updated as they change;
  with no link and every Wi-Fi radio switched off, it shows Wi-Fi as off rather
  than disconnected.
- On Windows the Wi-Fi menu is native: it lists the networks Native Wifi sees,
  scans, switches the radio, joins (writing a profile for a new network, or a
  new password for a saved one), leaves and forgets networks. A machine without
  a wireless interface or the WLAN service opens Settings instead.
- On Windows the bluetooth module shows the adapter's state and the device that
  connected last, from WinRT, updated as the radio switches and devices connect,
  disconnect, pair or unpair.
- On Windows the battery module shows the battery, from Windows' power status,
  updated when the power source or the charge changes.
- On macOS the battery module shows the internal battery, from IOKit's power
  sources, updated when macOS reports a power source change; plugged in and held
  below full (optimized charging) shows as plugged.
- On macOS the volume and mic modules show the default output and input, their
  level and mute, from CoreAudio, updated as they change; their click and scroll
  bindings mute and step the device. A device with only per-channel volumes,
  such as the built-in output, is read as their mean and set on each channel.
- On macOS the power-profile module shows Low Power Mode, as power-saver while
  it is on, updated when it turns on or off. It is read-only there.
- On macOS the network module shows the primary interface, its address, prefix
  and router, and on Wi-Fi the network's name and signal (waybar's scale from
  dBm), updated when the system's network state changes. Without Location
  permission macOS withholds the name, and the link still shows as Wi-Fi; with
  the Wi-Fi radio off and no link, it shows as disabled.
- On macOS the workspaces and window modules follow AeroSpace: its workspaces in
  its order, the focused one active, and the focused window's app and title; a
  click switches through `aerospace workspace`. AeroSpace's config runs
  `lyr event workspace` from `on-focus-changed` to have lyr read them again.
- `lyr event workspace` tells the running bar that something outside it changed
  the workspaces; only macOS acts on it.
- On macOS the Bluetooth module shows the controller's power and the last device
  to connect, from IOBluetooth, updated when the controller powers on or off or
  a device connects or disconnects.
- On macOS the Wi-Fi and Bluetooth menus open System Settings' Wi-Fi and
  Bluetooth panes, as Windows opens its Settings pages.
- On macOS the audio menu lists every output and input device with mute, a
  volume slider and steps, and a device's Default button makes it the default
  through CoreAudio. macOS has no per-program volume, so the Playback and
  Recording tabs are empty.
- Clicking a workspace switches to it, and with `workspaces.scroll = true` the
  wheel steps through them. A module's `[<module>.on]` table binds clicks and
  scrolling to a command (`{ exec = "…" }`) or a built-in action. Of the
  built-ins, `cycle_profile`, `cycle_profile_back`, `open_power_menu` and
  `toggle_dnd` work so far.
- `lyr quit` stops the running bar, and `lyr reload` reloads its config, keeping
  the running one when the new one is invalid, and `lyr toggle` hides and shows
  the bars. On Linux, while lyr is the notification daemon, `lyr dnd` turns
  do-not-disturb on or off and `lyr clear` dismisses every notification.
  `lyr panel clock` opens the clock panel and, on Linux, `lyr panel bluetooth`
  the Bluetooth menu and `lyr panel wifi` the Wi-Fi menu; the audio menu is not
  implemented yet. A second `lyr` exits when one is already running.
- On Linux lyr is the notification daemon when no other daemon (such as swaync)
  holds the name; `notifications.replace = true` takes it over. It advertises
  the `actions`, `body`, `body-markup` and `persistence` capabilities: a body's
  bold, italic, underlined and linked text is drawn so (a link is not opened),
  and `&amp;` and the other entities read as the characters they stand for.
  Notifications show as toasts at the top right, swaync's look, timed out as
  swaync times them, held up while the pointer is over them; a click runs the
  default action, a button under the body runs its action, and a middle click,
  or the close button the toast under the pointer shows, dismisses. The bell
  module shows whether any are held and whether do-not-disturb is on.
- On Linux a change of time zone (`timedatectl set-timezone`) redraws the clock
  at once.
- Tooltips on the power button, clock (the time zone and its offset), battery,
  power profile and Bluetooth modules, shown after half a second on a module and
  quickly when moving from one to the next, as waybar's GTK tooltips are.
- A click on the power button opens the power menu (Lock, Sleep, Hibernate,
  Shutdown, Logout, Reboot), driven by the arrow keys and Enter or the pointer.
  On Linux each entry asks logind as `systemctl` and `loginctl` do, and Logout
  asks the compositor (Hyprland, sway or niri) to end the session; on Windows
  each entry is its Win32 call (locking, sleep, hibernate, log out, reboot, shut
  down); on macOS Lock and Sleep are `pmset displaysleepnow` and
  `pmset sleepnow`, and Logout, Reboot and Shutdown ask System Events, with no
  Hibernate. `[power.menu]` sets an entry to a command instead
  (`lock = { exec = "hyprlock" }`).
- The clock panel's calendar starts its weeks on the locale's first weekday: on
  Linux and the BSDs from the region of the locale `LC_TIME` follows, through
  CLDR's week data and without running a program (Sunday for `en_US`, numbering
  weeks as waybar's `%U` then), on Windows and macOS from the system's setting.
- `[tray] spacing` sets the gap between the tray's items, 10 px by default as in
  the dotfiles' waybar, and `lyr import-waybar` carries waybar's `spacing`.
- `lyr import-waybar FILE` prints a waybar `config.jsonc` as a lyr config: the
  bar's settings, the layout and the modules lyr has, with what it could not
  carry listed at the top; waybar's Hyprland, sway and niri workspace and window
  modules all become lyr's. waybar's `style.css` is not read.
- A `window` module, not in the default layout: the focused window's title on
  Hyprland, sway and niri, as waybar's `hyprland/window` shows it, and on
  Windows the foreground window's, its program's name as `{class}`, with
  `{title}` and `{class}` placeholders and `max_length`.
- On Linux, the tray: lyr hosts StatusNotifierItems (Steam, Teams and the like),
  and serves `org.kde.StatusNotifierWatcher` when nothing else does. Each item
  shows as its icon, `tray.icon_size` tall (18 by default, and carried by
  `lyr import-waybar` from waybar's `icon-size`): its theme icon, looked up in
  the GTK icon theme and its own theme path, or the pixels it sends, its
  attention icon while it needs attention, and the theme's missing-image icon
  when it has none. Passive items are hidden; a click activates it, a middle
  click secondary-activates it, the wheel scrolls it, and a right click (or a
  left one on an item that is only a menu) opens its menu under the button, with
  submenus, check marks and disabled entries, or its own menu when it serves
  none.
- On Linux, the Wi-Fi menu, opened by a click on the network module or
  `lyr panel wifi`, over NetworkManager: a switch for the radio, the networks a
  scan found (one row per name, strongest first, the one in use marked), a fresh
  scan asked for on every open, Connect, which joins a saved network at once and
  asks for a new one's password in a masked field, and Forget, after a
  confirmation. WEP and enterprise networks are refused with a message. A saved
  network whose password fails is offered a new one; a new profile that fails on
  its password, or an open one that fails, is deleted. A failure after the menu
  closed comes as a notification.
- On Linux, the Bluetooth menu, opened by a click on the Bluetooth module or
  `lyr panel bluetooth`: the adapter's power, discoverable and pairable
  switches, a scan toggle, and each device with connect or disconnect, pair,
  trust, rename (a paired device) and forget. lyr is the pairing agent: a
  passkey to confirm shows at the top of the menu with Yes and No, and a PIN
  asked for by a device that pairs the legacy way is typed into it. The arrow
  keys move through its buttons and Enter presses the outlined one.
- The clock panel, opened by a click on the clock or `lyr panel clock` under the
  clock, as big as the calendar view it shows (the year or a month): waybar's
  year calendar, three months across with week numbers, in bold and today
  underlined, smaller as waybar's `<tt><small>` draws it and in
  `theme.calendar_font` when that is set; a right click switches to the month,
  scrolling moves through years or months, Escape closes it. Weeks start on
  Monday for now. On Linux, while lyr is the notification daemon, the
  notification centre sits below the calendar: Clear All, the do-not-disturb
  switch, the media players playing (title, artist, previous, play/pause, next)
  and the history, grouped by app, each entry with a close button while the
  pointer is over it.
- `lyr --stats` logs the bar's main-loop wake-ups, the events it applied and the
  frames it presented on each output, once a minute, to check that an idle bar
  stays idle.
- The bar logs to `~/.local/state/lyr/logs/lyr.log` and to stderr (`RUST_LOG`
  filters it), the window and GPU layers' messages with its own. The file is
  capped at 10 MiB: past it, it becomes `lyr.log.1`, replacing the one before.
- The config file `~/.config/lyr/config.toml` (`-c` to choose another), layered
  over built-in defaults that reproduce the waybar setup lyr replaces, with
  `[platform.linux]`, `[platform.windows]` and `[platform.macos]` override
  tables. An invalid config is an error naming the key, such as
  ``theme.border: `teal` is not a colour``.

[Unreleased]: https://github.com/kryptic-sh/lyr/compare/v0.8.1...HEAD
[0.8.1]: https://github.com/kryptic-sh/lyr/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/kryptic-sh/lyr/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/kryptic-sh/lyr/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/kryptic-sh/lyr/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/kryptic-sh/lyr/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/kryptic-sh/lyr/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/kryptic-sh/lyr/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/kryptic-sh/lyr/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/kryptic-sh/lyr/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/kryptic-sh/lyr/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/kryptic-sh/lyr/releases/tag/v0.1.0
