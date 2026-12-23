# Confirm the design choices made provisionally

2026-10-15

Each was chosen so work could go on. The alternative is in brackets.

- Muting the output leaves the mic alone; `volume.mute_links_mic` is off. (On.)
- The notification history is not kept across restarts. (Keep it on disk.)
- When another daemon owns the notification name, lyr steps aside unless
  `notifications.replace = true`. (Always replace.)
- MPRIS art is read from `file://` and `data:` URLs only. (Fetch `http`, which
  needs an HTTP client.)
- The Wi-Fi menu refuses enterprise and WEP networks and lists no hidden ones,
  as `.menu-wifi` did. (Support them.)
- The theme is a `[theme]` TOML table. (crcbl-ui's CSS stylesheet.)
- The palette is the CSS's, Tokyo Night mixed with Catppuccin. (Pure Tokyo
  Night.)
- swaync's `'Hadk Nerd Font'` and `0.2rem` action buttons are read as typos: lyr
  uses the bar's font and text size. (Copy them.)
- macOS workspaces are AeroSpace's only, and the macOS bar sits in the menu-bar
  strip with the menu bar auto-hiding. (A bar below the menu bar.)
- lyr stacks with the Windows taskbar and has no tray there. (Hide the taskbar;
  read Explorer's notification area, which taskbar updates break.)
- crcbl is not asked for a `set_panel` that returns the panel's size, on its own
  advice. (Ask for one.)
- With no Bluetooth controller the module is hidden, and the mic's tooltip names
  the source. (waybar's: the on icon, and the sink's name.)
- The clock panel keeps waybar's year mode, three columns and colours; right
  click and scroll act on the calendar in the panel; the clock's tooltip names
  the time zone; the mic's right click opens input devices.
- Calendar week numbers are waybar's (`%W` with a Monday start, `%U` otherwise).
  (ISO `%V`.)
- `theme.calendar_font` is the bar's proportional font, where waybar's `<tt>` is
  monospace. (`"monospace"`.)
- Calendar day and month names are English, and the first weekday is the
  locale's. (Localise: CLDR's names through `icu4x` or a transcription on Linux,
  `GetLocaleInfoEx`, `NSDateFormatter`; and a `clock.first_weekday` key.)
- A custom module has no `rotate`, `menu`, `menu_file` or `menu_actions`. (Build
  them; the menus mean parsing GtkBuilder XML.)
- The audio menu has no peak meters. (Capture audio on every node shown.)
- The Windows control pipe keeps the default security: other users can open it
  to read, which cannot send a request. (An owner-only DACL, which needs
  `widestring`.)

Recommendation (not an answer): keep them; each is what lyr does now, and none
of the alternatives has been asked for.
