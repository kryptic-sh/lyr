# Gaps in the tests

2026-10-15

- **App wiring.** `App` has no test harness. Untested: `App::held` (a tooltip
  held back while its module's menu is up) and its use in `bar::events`; the
  reload in `bar::requests` that clears `regions` while a bar awaits its new
  size; `App::close_menus` closing a panel where focus does not move, which no
  compositor tried does.
- **D-Bus glue.** The Bluetooth agent's and the tray's glue in
  `apps/lyr/src/sources.rs`, the sending of the Wi-Fi failure notice, and
  `follow_names` and `Host::register` in `lyr_sources::tray::linux`.
- **Toast clicks.** The daemon's half of activation tokens has a unit test; the
  bar's half was checked by hand in a nested Hyprland (2026-10-29), and no
  automated test clicks a toast. Activation tokens from the clock panel's
  entries, and on X11 and sway, were never tried. Headless sway in CI has no
  pointer, so it needs `wlrctl` and a compositor that has one, or a virtual
  pointer of lyr's own.
- **Defaults parity.** `the_defaults_match_the_dotfiles_waybar_config`
  (`lyr-config`) is ignored unless `LYR_WAYBAR_CONFIG` names a `config.jsonc`,
  so CI never runs it (passed 2026-10-20). The dotfiles removed theirs
  (`9edb246`): check in its last version and run the test.
- **`sway_e2e` opt-in.**
  `a_real_sway_switches_workspaces_focuses_an_app_and_logs_out` takes the sway
  named by `SWAYSOCK` and logs it out; only its first assertions protect a
  session. Guard it with an `LYR_E2E_SWAY` variable the job sets, as the
  Hyprland and niri tests do. The job checks no window title or urgency.
- **Flaky memory test.** `a_large_buffer_freed_once_configured_is_not_kept`
  failed once in a full run in WSL (2026-11-28): it reads the whole process's
  `RssAnon`, so another test allocating counts against it. Run it in a process
  of its own.
- **Generic media icon.** `with_no_art_and_no_entry_it_is_the_generic_icon`
  passes vacuously where no installed theme has the icon.
