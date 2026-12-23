# `build` does not use the shared toolchain action

2026-12-22

It keeps `setup-rust-toolchain`, `rustup update` and `rust-cache`, where the
check jobs use `rust-checks` and the others `rust-setup`, which now runs on
macOS and Windows too. It was left because it is the job that makes the release
binaries.
