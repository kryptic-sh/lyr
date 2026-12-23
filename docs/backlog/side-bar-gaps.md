# Gaps left in side bars

2026-11-04

- Network's glyph needs more than 40 px, so a narrower bar cuts it (seen on niri
  at widths 40 and 50, `31d06e2`). The mic and a muted volume did the same and
  now fall back to their glyph; not seen on a narrow bar since.
- On Wayland, another client's top bar arranged after lyr's side bar may leave
  the side bar starting at the output's top while a panel's area starts below
  that bar, so a panel opens lower than its module. Reasoned, not seen.
- X11 has not been tried. Hyprland was checked nested in KWin only, through
  `7df9b87`: wrapping, the row hit area and the tray clamp are unchecked there
  ([manual check](../manual-checks.md)).
