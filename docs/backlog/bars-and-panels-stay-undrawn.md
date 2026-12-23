# Bars and panels can wait for a size that never comes

2026-10-28

**A panel, at a fractional scale.** `Surface::awaiting_size` rounds
`logical * scale`, where crcbl-shell first rounds the logical size to whole
pixels and then scales, so a fractional content size can come out a pixel apart
(200.4 at 1.5: lyr 301, crcbl 300). If crcbl's figure is the window's current
size, no `Resized` comes and the panel waits, undrawn. Not reproduced, and not
checked whether lyr's panel sizes are ever fractional. crcbl's answer: after
`set_panel`, hold the frame until the next pump only, then draw at whatever size
the window has, so no rounding is copied
([why that works](../crcbl.md#behaviour-lyr-leans-on)). The frame must still not
be drawn before that pump, or new content lands in the old swapchain. Asking
crcbl for a `set_panel` that returns the size is
[not needed for that](provisional-defaults.md).

**A bar, after a reload that changes `[bar]`** (`bar/requests.rs`). If the
compositor answers with the size the bar already had, crcbl sends no `Resized`,
and the bar is neither drawn nor hit-tested until a later resize. A bar still
has to wait for the configure along its length. Raised by review, not
reproduced.
