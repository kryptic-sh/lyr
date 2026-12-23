# An ellipsis cut can split a character

2026-11-04

Both cuts that end text with an ellipsis walk it by `char`: `cut` in
`lyr_core::draw::vertical` (a side bar's label or button name, by pixels) and
`cut` in `lyr_core::window` (the window title at `max_length`). A grapheme of
several chars, such as a letter with a combining accent or a ZWJ or flag emoji,
can be cut inside, so the text before the ellipsis ends in half of it. Reasoned
from the code, not seen.

- Cut at cluster boundaries, with `unicode-segmentation` as a direct dependency.
- Leave the cut by `char`.

Recommendation (not an answer): take it; `unicode-segmentation` is already in
`Cargo.lock` through other crates.
