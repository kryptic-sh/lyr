# Popups and menus

Tooltips, the clock panel, the power, Wi-Fi, Bluetooth, audio and tray menus,
all drawn by lyr with the bar's renderer and theme. Where they sit and how each
compositor treats them is in [surfaces.md](surfaces.md). Opening one closes the
others.

A click in the Wi-Fi, Bluetooth and audio menus acts when the button goes down,
so the pushed-in shade is feedback that it landed, not a chance to back out.

## Tooltips

Timed as GTK 3 times waybar's, and styled as waybar's `tooltip` block renders:
square and borderless, since its `* { border: none; border-radius: 0 }` reaches
it, with Adwaita's padding. Adwaita's text shadow is not carried. The clock's
tooltip names the time zone and offset (the zone's name on Linux only), since
the calendar moved to the panel.

## Clock panel

Laid out as GNOME's date menu: the calendar, then swaync's widgets in swaync's
order (title with Clear All, Do Not Disturb, media players, history). One panel
for both was the owner's decision (2026-10-16).

The calendar is waybar's clock tooltip: year mode, three months across, week
numbers on the right, the format's colours, bold, today underlined, with right
click and scroll acting on it. Week numbers follow waybar (`%W` with a Monday
start, `%U` otherwise), not ISO, and weeks start on the locale's first weekday,
read in-process: on Linux and the BSDs from the locale's region through CLDR
47's `weekData`, so it is the same on glibc and musl and needs no program (the
owner's rule, 2026-10-22). A locale customised away from CLDR is not followed,
and `C` or `POSIX` falls back to Monday. Names are English; they, the font and
the numbering are [provisional](backlog/provisional-defaults.md).

## Power menu

`.menu-power`'s entries and labels, with lyr's own look, since that menu drew in
another program. On Linux the calls are the ones `systemctl` and `loginctl`
make, read at systemd v262.1, so Sleep honours `sleep.conf` as `systemctl sleep`
does (it needs systemd 256). Whether the screen then locks on Lock depends on
something listening for logind's `Lock` signal. On macOS, Lock is
`pmset displaysleepnow`, which locks only if the Mac asks for its password on
wake.

## Wi-Fi

It replaces the dotfiles' `.menu-wifi` and carries what that script learned
(`lyr_core::wifi_menu`). The D-Bus names lyr uses match NetworkManager 1.58.1's
introspection XML (checked 2026-10-20). On Windows the menu is Native Wifi.

## Bluetooth

It replaces bluetui: the adapter's switches and scan, paired devices first,
connect, pair, trust, rename and forget, with lyr as the pairing agent
(`DisplayYesNo`), to match bluetui 0.8.2's documented actions.
[Favourites are open](backlog/bluetooth-favourites.md). A PIN is drawn as typed,
not masked, as GNOME's and Windows' dialogs show it. BlueZ has no "connecting"
state, so lyr keeps its own until the request is answered; the busy button is a
spinner in a square, because a word such as "Disconnecting…" widened the whole
menu (the owner's call, 2026-11-26).

## Audio

It replaces wiremix, with its five tabs (playback, recording, output devices,
input devices, configuration) as read at v0.11.0. A right click on volume opens
output devices, as `wiremix --tab output` did; on mic it opens input devices,
which is new ([provisional](backlog/provisional-defaults.md)). wiremix's peak
meters are [left out for now](backlog/provisional-defaults.md): they need audio
capture on every node shown. On Windows the default device is set through the
undocumented `IPolicyConfig`, in crcbl.

## Where Windows and macOS differ

Windows' menus are native. They send to Settings what it has no public API for
(connecting a paired Bluetooth device), and with no Bluetooth adapter, or no
WLAN service running, the module's click opens Settings instead. macOS' audio
menu is native, and its Wi-Fi and Bluetooth menus open Settings panes although
it has APIs for both. The `x-apple.systempreferences:` URLs are from community
sources of the Ventura era, not Apple's documentation. Building the
[native macOS menus](backlog/macos-native-menus.md) is an open question.
