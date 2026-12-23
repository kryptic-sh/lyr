# The idle target and the measurements owed

2026-10-20

- **Idle wake-ups.** The target is one a minute; each clock minute costs three
  on Linux: the tick, Mesa's own traffic on the shared Wayland connection, and
  the compositor's `FrameReady` ([performance](../performance.md#targets)). Any
  data on the socket ends crcbl's `poll` (traced with `WAYLAND_DEBUG`,
  2026-10-22), so the Mesa one is a change to ask of crcbl.
- Retake the Linux startup timings in a quiet window: they were taken at load
  average 16.7 ([performance](../performance.md#measured-on-linux-2026-10-29)).
- Retake the Windows idle figures: they predate the notification poll.
- Idle cost with more than one output, with VRR, and on macOS.
- The Windows open-and-close memory cycles on crcbl 0.13.0 or later.
