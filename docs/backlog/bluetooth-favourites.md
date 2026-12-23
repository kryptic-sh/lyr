# Where Bluetooth favourites live

2026-10-19

The Bluetooth menu has no favourites, the one action of bluetui's it lacks.
bluetui (master `ff92b24`, `src/favorite.rs`) keeps them as addresses in
`favorites.txt` under its data directory, sorts them first and marks them. lyr
keeps no such state.

- A file lyr writes under `~/.local/share/lyr/`; the menu can toggle it.
- A `bluetooth.favourites` list in `config.toml`: declarative, but the menu
  cannot toggle it, since lyr never writes the config.
- No favourites.

Recommendation (not an answer): no favourites; the menu already lists paired
devices first (`bluetooth_menu::order`).
