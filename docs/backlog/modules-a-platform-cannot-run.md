# Refuse or skip a module the platform cannot run?

2026-10-15

Validation refuses it (``the `tray` module is not supported on windows``), and
the bar does not start. The design also said the opposite: log that the module
is not supported and why, and leave it out, with its source returning a typed
`Unsupported { reason }`. No such type exists.

- Keep refusing: a typo'd platform table is caught, but one config file fails on
  a second platform unless it uses `[platform.*]`.
- Skip with a logged reason: one file serves every platform.

Recommendation (not an answer): keep refusing; the `[platform.*]` tables already
let one file serve every platform.
