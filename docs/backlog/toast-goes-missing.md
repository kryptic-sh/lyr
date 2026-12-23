# A toast can go missing for a moment

2026-10-26

Seen twice in nested Hyprland. A second toast was missing from a screenshot two
seconds after it arrived and up in the next (link bodies, pointer moved by
`wlrctl`); plain toasts 0 to 1 s apart did not reproduce it. On 2026-10-28,
after three volume notices replacing one another 0.5 s apart, an older toast was
missing 1.5 s on and back 2 s later; ten runs captured every 100 ms did not show
it again. A frame drawn at the old size while the panel grew, fixed the same
day, would explain a missing older toast but not for that long.
