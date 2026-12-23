# `SIGRTMIN+N` for custom modules?

2026-11-04

waybar reruns a custom module on `SIGRTMIN+N`; lyr only on `lyr signal N`, so
users' scripts that run `pkill -RTMIN+N waybar` have to change. A POSIX handler
needs `signal-hook`, or tokio's `signal` feature, which adds no crate to
`Cargo.lock` (`signal-hook-registry` is there already; zbus turns on tokio's
`process` on macOS only, so a Linux build would gain it). `SIGRTMIN()` needs
`libc` as a direct dependency.

- Take one of them.
- Keep `lyr signal N` alone.

Recommendation (not an answer): keep `lyr signal N`; it works on every platform,
Windows among them, which has no POSIX signals.
