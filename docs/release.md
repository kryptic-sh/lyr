# CI and release

`.github/workflows/ci.yml` and `cron.yml` say what runs; this is why.

- The pipeline is tmxr's shape, on the shared composite actions of
  `kryptic-sh/actions`, pinned by commit.
- `build` needs only `preflight`, `linux`, `windows` and `macos`, so a push to
  `main` is not held back by the slow Hyprland job. `github-release` needs every
  check, so nothing is public while one is red.
- No musl build: crcbl opens libwayland and the Vulkan loader with `dlopen`,
  which a static musl binary cannot. No `.deb`, `.rpm` or Alpine package. Intel
  macOS was dropped on 2026-12-22.
- `smoke-cross` only runs `lyr --version` from the Linux aarch64 archive: no
  runner has a desktop to open the bar on.
- `pkg/aur/` holds only the AUR repository's `.gitignore`: the shared actions
  generate the PKGBUILD, formula and manifest from `lyr-bin`'s `Cargo.toml`.

## Recovering a release

A full re-run of the workflow, or a dispatch from the tag, fails at
`github-release` once that job has succeeded, on purpose: published binaries and
their checksums must not be replaced by rebuilt ones, which would break the AUR,
Homebrew and Scoop. Recover with "Re-run failed jobs", as v0.1.0 and v0.8.0 were
([what is untried](backlog/release-paths-not-run.md)).

## Rehearsal

`rehearse-release` dry-runs `github-release` and the crates publish on pushes to
`main` and manual runs. The `aur-bin`, `brew-tap` and `scoop-bucket` dry runs
read the current version's release, so the bump commit's run, before its tag,
skips them with a notice: their first run against a new version is the real one.

## Secrets

The publish jobs run in the `release` environment, which exists with a `v*` tag
policy and holds no secrets, so they read the organisation's. Whether that stays
is [open](backlog/publish-secrets.md).
