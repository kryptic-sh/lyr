# Carry waybar's `rewrite` and `separate-outputs`?

2026-10-20

waybar's `hyprland/window` can rewrite titles by regular expression, show each
output's own focused window, and show an app icon. `rewrite` needs the `regex`
crate, new to lyr; `separate-outputs` needs Hyprland's per-monitor active
window; an icon would use `crcbl-image`'s theme lookup, as the tray does.

- Carry some or all of them.
- Keep the module to `{title}`, `{class}` and `max_length`.

Recommendation (not an answer): keep it as it is; the default layout has no
window module.
