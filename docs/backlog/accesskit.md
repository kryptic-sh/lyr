# Turn on crcbl's accessibility support?

2026-10-16

crcbl-shell's `accesskit` feature gives each window an `accesskit_unix` adapter
that Orca can read and press (released by 0.21.0). lyr does not turn it on.
`accesskit_unix` 0.24, still what crcbl 0.22.0 has, brings zbus 5 beside lyr's
zbus 6, and crcbl ignores three RustSec "unmaintained" advisories on zbus 5's
crates meanwhile.

- Take it now, with two zbus versions in the build.
- Wait for an `accesskit_unix` on zbus 6.

Recommendation (not an answer): wait; lyr's D-Bus code is on zbus 6, so taking
it now builds a second zbus into the bar.
