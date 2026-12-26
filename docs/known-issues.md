# Known issues

Faults in software we depend on that we cannot fix here. Work of ours that
follows from one is a [backlog](backlog/README.md) item.

## NVIDIA's Wayland driver crashes when a second presenter is torn down

- **Looks like:** a segfault in `libnvidia-eglcore` when one of two
  `Presenter`s, each on a device of its own, loses its swapchain, such as when a
  monitor is unplugged. Seen with driver 615.78 on an MX550.
- **More:** the cause and its state upstream are in
  [crcbl's entry](https://github.com/kryptic-sh/crcbl/blob/main/docs/known-issues.md#nvidias-wayland-wsi-crashes-with-a-device-per-window).
  lyr avoids it by opening surfaces on one shared device where that device can
  present to them ([surfaces](surfaces.md#presenting)); whether to report it is
  a [backlog](backlog/nvidia-two-presenter-crash.md) item.
