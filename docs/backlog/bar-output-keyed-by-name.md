# A bar's output is keyed by its shown name

2026-11-28

`Window::monitor` is set from crcbl's `MonitorInfo::name` (`bar/events.rs`) and
compared with the compositor's connector names, in the per-output workspace
filter (`modules.rs`) and the focused-output check (`bar/requests.rs`); it is
also handed to scripts as `WAYBAR_OUTPUT_NAME` and `LYR_OUTPUT_NAME`. Where a
backend's `name` is the monitor's model or `wl-output-N`, per-output workspaces
and scripts get the wrong key. Key them by `MonitorInfo::connector` when it is
known, as `lyr_shell::bars` does for `[bar] output`. Not reproduced: on sway and
Hyprland `name` is the connector.
