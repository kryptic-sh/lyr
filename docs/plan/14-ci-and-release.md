# 14 — CI and release

## Template

tmxr's pipeline (which mirrors hrdr's) is the template. lyr copies its shape:
checks now, release jobs at the first release.

## Phase 1 — now (scaffold)

Checks only, no deploy steps. `.github/workflows/ci.yml`, triggered on
`pull_request`, `push` to `main` and `v*` tags, and `workflow_dispatch`:

| Job        | Runs on | What                                                                                                                                         |
| ---------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `linux`    | ubuntu  | `rust-checks` with fmt, machete, deny and audit; smoke run, Nerd Font glyphs, lavapipe render, leak guard                                    |
| `windows`  | windows | `rust-checks`; smoke run, leak guard                                                                                                         |
| `macos`    | macos   | as `windows`                                                                                                                                 |
| `sway-e2e` | ubuntu  | `lyr_wm::sway`'s ignored test against a headless sway with two outputs, started in a private `XDG_RUNTIME_DIR` as crcbl's Wayland suite does |

`rust-checks` runs clippy, the build, nextest and the doctests; on Linux also
`cargo fmt`, `cargo machete`, `cargo deny` (licenses, bans, sources, advisories)
and `cargo audit`. The smoke run builds `lyr-bin` and runs `lyr --version`,
`lyr --help` and the completion and man page flags, and on Windows loads the
PowerShell completions. The leak guard (tmxr's) runs the suite with `$HOME` and
the XDG directories at an empty sentinel, and fails if a test writes there or
into lyr's real directories.

Conventions carried over from tmxr: `RUSTFLAGS=-D warnings`,
`CARGO_TERM_COLOR=always`, `FORCE_JAVASCRIPT_ACTIONS_TO_NODE24`, a concurrency
group that cancels a superseded pull request or branch run, never a tag's or a
manual run, `fail-fast: false` matrices and `actions/checkout@v7`. The check
jobs and their machete, deny and audit runs are the shared actions now (Phase
2b); `build` keeps `actions-rust-lang/setup-rust-toolchain@v2` with
`toolchain: stable` + `rustup update` and `Swatinem/rust-cache@v2`.

Also: `.github/workflows/cron.yml` (`cargo deny` on Mondays at 06:00 UTC),
`.github/dependabot.yml`, `CODEOWNERS`, the PR and issue templates, and
`.config/nextest.toml`.

### When crcbl arrives (M1)

- **Git dependency:** `deny.toml` gains `allow-git` for
  `https://github.com/kryptic-sh/crcbl` until crcbl is on crates.io, as tmxr did
  for its crossterm fork. The entry is removed when crcbl publishes.
- **Toolchain:** lyr's `rust-version` follows crcbl's (1.98 since lyr took on
  `crcbl-shell`), and is raised with each crcbl bump that raises it.
- **Linux system packages:** crcbl `dlopen`s libwayland and the Vulkan loader at
  runtime, so they are not needed to build. Whether the Linux runner needs any
  `-dev` packages (crcbl's own docs mention `libasound2-dev` for its audio
  crate, which lyr does not use) is checked when the dependency is added, not
  assumed.
- **Headless render tests** run on the ubuntu runner only
  ([13](13-testing.md#2-integration-tests)).

## Phase 2 — release (M11)

tmxr's release jobs, renamed for lyr, in `.github/workflows/ci.yml`:

- `build`, on every push that is not a pull request: Linux gnu (x86_64 and
  aarch64, glibc 2.28 through `cargo zigbuild`), Windows MSVC, and macOS aarch64
  at a deployment target of 11.0 (crcbl's Metal floor); the tag ↔ `Cargo.toml`
  version check (now `preflight`, Phase 2b); `.tar.gz` / `.zip` + `.sha256`. The
  three it builds natively run `lyr --version` there; `smoke-cross` checks the
  Linux aarch64 archive's `.sha256` and runs `lyr --version` from it on an arm64
  Linux runner, and publishing waits on it. No musl build: crcbl `dlopen`s
  libwayland and the Vulkan loader, which a static musl binary cannot.
- `package`: `cargo package --workspace`, every crate built from its package as
  `cargo publish` builds it, so a crate that cannot publish fails on main rather
  than stranding the crates after it on a tag.
- On a `v*` tag: `github-release`, `publish-crates` (the app is `lyr-bin` on
  crates.io, since `lyr` there is another project's, and its binary is still
  `lyr`), `aur-bin` (`lyr-bin`), `brew-tap` (`kryptic-sh/homebrew-tap`),
  `scoop-bucket` (`kryptic-sh/scoop-bucket`), and the `tag-release-status`
  aggregate that fails the tag run if any job did not succeed; see Phase 2b for
  how they are wired.
- `pkg/aur/` holds only the `.gitignore` the AUR repository keeps: there are no
  package templates, as the shared actions generate the PKGBUILD, the formula
  and the manifest from `lyr-bin`'s `Cargo.toml`. The AUR package depends on
  what lyr opens at run time: `wayland`, `vulkan-icd-loader`, `libxkbcommon` and
  `fontconfig`.

The binary prints its own completions and man pages (`--completions`, `--man`,
`--man-dir`), and `[package.metadata.kryptic]` has `aur-bin` and `brew-tap`
install them; the Scoop manifest's note says how to enable the PowerShell
completions. The release archives carry neither. Not carried from tmxr: `.deb` /
`.rpm` / Alpine packages. The org secrets `AUR_SSH_KEY`, `BREW_SSH_KEY`,
`SCOOP_SSH_KEY` and `CARGO_REGISTRY_TOKEN` are visible to every repo in the org.
The site entry on kryptic-sh.github.io is the owner's.

## Phase 2b — the shared actions

The checks and the release call the shared composite actions of
[kryptic-sh/actions](https://github.com/kryptic-sh/actions), pinned by commit
with the release tag in a comment beside it (Dependabot's `github-actions`
ecosystem bumps both), as tmxr and gpur do (tmxr's
`docs/plan/14-ci-and-release.md` describes the pattern):

- Checks: `linux`, `windows` and `macos` each run `rust-checks`, which installs
  the toolchain as `rust-setup` does, following `rust-toolchain.toml`, and runs
  the cargo checks, on Linux with machete, deny and audit; `cron.yml` runs the
  `cargo-deny` action. `rust-setup` replaces the toolchain steps in `sway-e2e`,
  `hyprland-e2e`, `package`, `publish-crates` and `rehearse-release`. `build`
  keeps `setup-rust-toolchain`.
- Verdicts: `ci-verdict` is `CI result` (every check job, `package`, and the
  release jobs that run off a pull request succeed; `allow-skipped` names the
  ones a pull request skips by design) and `tag-release status` (every job
  succeeds on a tag, only `aur-bin`, `brew-tap` and `scoop-bucket` may be
  skipped, for a prerelease).
- Release, on a `v*` ref only (a `workflow_dispatch` from a branch publishes
  nothing). `preflight` checks the tag against the workspace version and
  dry-runs `github-release`. `build` needs `preflight`, `linux`, `windows` and
  `macos`, and each leg only uploads a workflow artifact (archive and
  `.sha256`). `github-release` needs `build`, `smoke-cross`, `package` and every
  check job, then downloads the artifacts and creates the release with the
  changelog's notes and every file in one step. Then `publish-crates`
  (`crates-publish`, with the order from `cargo metadata`, in
  `environment: release`), then `aur-bin`, `brew-tap` and `scoop-bucket` (the
  shared `aur-bin`, `brew-tap` and `scoop-bucket` actions) in
  `environment: release`. A prerelease tag skips them.
- `rehearse-release` runs on every push to `main` and every manual run from a
  branch: `github-release` and `crates-publish` in dry-run mode, so a packaging
  or changelog problem shows before a tag. Once the current version's release
  exists, `aur-bin`, `brew-tap` and `scoop-bucket` dry-run against it too; the
  bump commit's run, before its tag, skips them.

The `release` environment must exist, restricted to `v*` tags; it holds no
secrets yet (see the backlog).

## Phase 3 — later

- A weekly fuzzing job for the Hyprland event parser and the config loader.
