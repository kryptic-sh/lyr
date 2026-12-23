# A notification can hang every Linux source

2026-12-23

`icons::read` opens any path, and `Icons::uri_or_name` passes it an absolute
path or a `file://` URI as `Notify` gave it (`app_icon`, `image-path`). Opening
a FIFO blocks until someone writes to it, on the `lyr sources` thread that every
source shares, with `Daemon::icons` locked. Tray icons and `mpris` art go
through the same `read`. Read from the code, not reproduced.

The fix: refuse anything that is not a regular file before reading; then take
the reads off the async runtime with `spawn_blocking` (`lyr-sources` needs
tokio's `rt` feature), the `desktop_entry` reads among them, keeping `Notify`
calls in order. It needs a test that fails without the fix.
