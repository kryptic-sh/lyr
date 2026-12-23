# Major updates waiting in the Windows crates

2026-12-09

Held out of the v0.7.1 cut as a breaking migration of their own, and still open
as Dependabot pull requests (checked 2026-12-23): `windows-core`,
`windows-collections` and `windows-future` 0.100 to 0.101 (#24, #27, #28),
`windows-bindgen` 0.100 to 0.104 (#33) and `windows-sys` 0.61 to 0.101 (#25).
Move them together and regenerate `lyr_sources::bluetooth::windows::bindings`.

Retry the default or module style then: 0.100's default style did not compile
with a member filter (it used statics interfaces, `First` and
`TypedEventHandler::new` that it had not generated), and its minimal style only
flat (2026-11-02).
