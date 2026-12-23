# Report the two-presenter crash to NVIDIA?

2026-10-22

On an NVIDIA MX550 (driver 615.78) under Wayland, a process with two
`Presenter`s segfaults in `libnvidia-eglcore` when the second's swapchain is
torn down (found by office-crcbl; Intel and lavapipe are fine). lyr and crcbl
work around it with a shared device ([rendering](../surfaces.md#presenting)).
Nobody has reported it to NVIDIA.

- Report it.
- Leave it at the workaround.

Recommendation (not an answer): report it; lyr only works around it, with one
shared device in `lyr-render`, and a surface that device cannot present to still
gets a second one.
