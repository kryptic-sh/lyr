# Move macOS audio onto crcbl's mixer

2026-10-22

The owner decided that audio control belongs in crcbl
([modules](../modules.md#audio)). Linux and Windows are on `crcbl-mixer`; macOS
still uses lyr's CoreAudio code (`lyr_sources::audio::macos`), which follows
when crcbl builds its CoreAudio backend. With it the audio menu's once-a-second
re-read while open (`MENU_REFRESH`) can go.

Not verified on Linux: MakeDefault on an output, SetPort between two real ports,
a Bluetooth sink, and the PulseAudio backend against a real PulseAudio daemon
(run only through `pipewire-pulse` with `CRCBL_MIXER_BACKEND=pulse`).
