# Report the two-presenter crash to NVIDIA?

2026-10-22

[NVIDIA's Wayland driver crashes](../known-issues.md#nvidias-wayland-driver-crashes-when-a-second-presenter-is-torn-down)
when a second `Presenter` is torn down (Intel and lavapipe are fine). lyr and
crcbl work around it with a shared device. Nobody has reported it to NVIDIA.

- Report it.
- Leave it at the workaround.

Recommendation (not an answer): report it; lyr only works around it, with one
shared device in `lyr-render`, and a surface that device cannot present to still
gets a second one.
