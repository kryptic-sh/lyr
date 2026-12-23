# Build the macOS Wi-Fi and Bluetooth menus without a Mac?

2026-10-20

The menus were to be native wherever there is a public API: CoreWLAN can scan
and join (the scan's names need Location permission), IOBluetooth can list,
connect and pair. Both open the System Settings panes today (`settings::Page`,
URLs from Ventura-era community sources). Nothing here can run a native menu,
and CI's Mac has no Wi-Fi, so it could be checked only to compile and to find no
networks. Neither API has been read for the menus.

- Build them blind.
- Wait for a Mac.
- Keep the Settings panes.

Recommendation (not an answer): keep the panes until there is a Mac; nothing lyr
has could show a native menu working.
