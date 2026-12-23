# A weekly fuzz job?

2026-10-15

The design wanted a weekly CI job fuzzing the Hyprland event parser and the
config loader. The usual way is `cargo fuzz` (a tool CI installs) with a `fuzz/`
crate on `libfuzzer-sys`, new to lyr and needing a nightly toolchain for that
job only. The parsers have table tests from recorded and malformed input
meanwhile.

- Add the job.
- Leave fuzzing out.

Recommendation (not an answer): leave it out; `rust-toolchain.toml` pins stable,
and the parsers have their table tests.
