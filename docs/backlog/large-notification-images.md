# Large notification images are refused, not scaled

2026-10-29

A notification picture over 1024 pixels a side (`icons::LIMITS`) is refused, so
a screenshot tool's notification naming the screenshot shows no image, where
swaync showed it scaled down. Scaling means decoding it whole for a moment (a 4K
PNG is 33 MB of pixels), against the memory the bar holds
([performance](../performance.md#measured-on-linux-2026-10-29)).

- Scale large pictures down.
- Keep refusing them.

Recommendation (not an answer): scale them; tray icons already go through
`crcbl-image`'s resize, and `memory::configure` hands large buffers back once
freed.
