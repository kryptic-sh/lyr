# Keep the objc2 framework crates?

2026-10-20

The macOS sources take `objc2-io-kit`, `objc2-core-audio`,
`objc2-core-foundation`, `objc2-foundation`, `objc2`, `block2`,
`objc2-system-configuration`, `objc2-core-wlan` and `objc2-io-bluetooth`. The
dependency list in lyr's design had a row for "`objc2` + `objc2-core-audio`, …",
read as covering the `objc2` family; the row carried no "needs approval" note.

- Keep them all.
- Name the ones the row did not mean; those sources come out until a decision.

Recommendation (not an answer): keep them; `crcbl-mtl` already brings `objc2`,
`objc2-core-foundation` and `objc2-foundation`, and the rest are the same
family's bindings for the frameworks the sources call.
