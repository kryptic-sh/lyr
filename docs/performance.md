# Performance and power

A bar is on screen all day, so its idle cost is its real cost.

## Targets

| Measure             | Target                                           |
| ------------------- | ------------------------------------------------ |
| Wake-ups while idle | the clock's one a minute, and nothing else       |
| CPU while idle      | 0 % at `top`'s precision over 5 minutes          |
| GPU while idle      | no presents between changes                      |
| Event to pixels     | presented in the compositor's next frame         |
| Resident memory     | measured and held, not guessed: drivers dominate |

They are met by having every source push (no polling, apart from Windows'
notification listener, the macOS audio menu while open and a custom module's own
`interval`), a clock that ticks per minute unless its format shows seconds,
drawing only what changed, and menus, toasts and their timers that cost nothing
while closed. `lyr --stats` logs wake-ups, events and presents once a minute; it
is in every build, since the idle test is about the build people run, and adds
no wake-up of its own. Check from outside with `perf trace -s -p <pid>` or
`powertop` (Linux), ETW (Windows) or `powermetrics --show-process-wakeups`
(macOS).

The wake-up target is missed by two: an idle minute on Linux costs three, the
tick, Mesa's own Wayland traffic about 14 ms later, and the compositor's answer
to the frame gate. Any data on the shared socket ends crcbl's `poll`, and
nothing in lyr drives it ([open](backlog/measurements-owed.md)). Waking the bar
only when something it draws changed (Wi-Fi scans, audio streams, tray items,
UPower's re-sends) is what brought it down from 13.

## Measured on Linux (2026-10-29)

A release build in a nested Hyprland on an Intel RPL-U laptop with Mesa, warm
caches, **load average 16.7 on 12 cores** while other sessions built, so the
timings are typical of 8 runs but not comparable with anything until
[retaken](backlog/measurements-owed.md).

- First frame about 40 ms after `main`: font load about 15 ms (10 – 13 ms of it
  fontconfig's first lookup), Vulkan instance and device about 10 ms, swapchain
  about 5 ms, the first frame's pipelines about 11 ms. A cold first run took 177
  ms.
- Resident at start 34.5 MB (12.4 MB anonymous); 36.6 MB after the clock panel
  and audio menu with the heap trimmed (43.5 MB before). Thirty clock and twenty
  audio open-and-close cycles grew nothing.
- Fifteen notifications naming a 28 MB wallpaper peak at 38.9 MB and settle at
  31 MB, with `icons::MAX_FILE_BYTES` and `memory::configure`; without them 67
  MB and 59 MB.
- The owner's live 0.4.0 bar: a 104.8 MB high-water mark after a day, 22.5 MB
  resident then. At rest, 65 context switches and under 10 ms of CPU a minute;
  over 8 hours of desktop use, 3.4 s of CPU, the wake-ups real changes.

Not worth it at a first frame of about 40 ms: loading the font beside the GPU's
opening would save at most 15 ms and make every use of the text wait. Skipping
fontconfig's init by remembering faces would save nothing, as the fallback list
needs it anyway.

## Measured on Windows (2026-10-29)

Release builds on an RX 7900 XTX (display) with a Radeon iGPU, Hack Nerd Font
Propo not installed.

- Startup to the first present, total CPU 7.5 – 13.4 % before each run, 5 runs
  each, interleaved: dGPU 439 – 510 ms (`D3D12CreateDevice` 309 – 369 ms of it),
  iGPU 458 – 485 ms (864 ms on its first run after the dGPU). Startup there is
  driver time. DRED, which crcbl-dx12 keeps on to locate a device loss, costs
  none of it (287.6 ms without against 284.4 with, 20 mirrored pairs).
- Memory with crcbl 0.13.0: 76.7 – 81.6 MB working set, 76.4 – 76.9 MB private,
  5 s after the first present (0.12.1: 131.6 – 134.5 and 157.4 – 160.1, having
  read every system fallback face whole). No growth over 10 clock and 10 audio
  cycles on 0.12.1, not rerun since; the AMD driver holds about 30 MB.
- Idle: 2 wake-ups, 1 event and 1 present a minute, 47 ms of CPU over 310 s.
  Measured before the bar polled Windows' notifications
  (`windows_notifications::POLL`), so it is owed again.
