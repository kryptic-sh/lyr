# 18 — Refactor: file seams, long functions, names and Rust idiom

**Status:** planned, 2026-12-23. The owner asked for a refactor plan for all the
code. Nothing is done, and nothing starts until the owner says so.

`AGENTS.md` has the rules for every slice: splitting is a move, one move or cut
per commit, a rename in its own commit.

## Survey

Measured at `14119e9`: 211 `.rs` files, 36,581 production lines and 23,913 test
lines, inline test modules counted as tests. No test file is near 3,000 lines.
Outside Rust, the workflows, scripts and `defaults.toml` were counted with `wc`.

| File                                                   | Prod / tests | Verdict                                                                                                      |
| ------------------------------------------------------ | ------------ | ------------------------------------------------------------------------------------------------------------ |
| `apps/lyr/src/sources.rs`                              | 2,715 / 188  | Split by source: audio, bluetooth, network, tray, notifications, workspaces, wayland, battery, power_profile |
| `crates/lyr-sources/src/bluetooth/windows/bindings.rs` | 1,721 / 0    | Leave: generated                                                                                             |
| `.github/workflows/ci.yml`                             | 1,093 lines  | Leave: see decision 1                                                                                        |
| `apps/lyr/src/bar/events.rs`                           | 826 / 100    | Split: Bluetooth, clock panel, toast clicks and power menu each get a `bar/` module                          |
| `apps/lyr/src/bar.rs`                                  | 822 / 0      | Split: the Bluetooth menu and clock panel methods join them                                                  |
| `apps/lyr/src/menu_panel.rs`                           | 770 / 521    | Split: `menu_panel/place.rs` (where a panel or popup goes)                                                   |
| `crates/lyr-core/src/draw.rs`                          | 660 / 0      | Split: `draw/horizontal.rs`, beside `draw/vertical.rs`                                                       |
| `crates/lyr-sources/src/tray/linux.rs`                 | 641 / 0      | Split: `tray/linux/watcher.rs` (the watcher; the host stays)                                                 |
| `apps/lyr/src/modules.rs`                              | 537 / 395    | Split: `modules/data.rs` (what the sources said, apart from drawing it)                                      |
| `crates/lyr-config/src/lib.rs`                         | 513 / 0      | Split: `validate.rs` (checking, apart from loading and merging)                                              |
| `crates/lyr-sources/src/notifications/linux.rs`        | 490 / 0      | Split: `notifications/linux/client.rs` (sending a notice, apart from being the daemon)                       |
| `crates/lyr-sources/src/icons.rs`                      | 306 / 0      | Split: `icons/theme.rs` (which icon theme the user has, apart from reading pictures)                         |
| `crates/lyr-wm/src/{hyprland,niri,sway}/mod.rs`        | under 200    | Rename to `x.rs`: the rest of the repository uses `x.rs`                                                     |
| `crates/lyr-config/src/schema.rs`                      | 601 / 0      | Leave: declarative                                                                                           |
| `crates/lyr-sources/src/audio/macos.rs`                | 628 / 17     | Leave: one backend, and it goes when macOS moves to `crcbl-mixer`                                            |
| `crates/lyr-sources/src/audio/mixer.rs`                | 543 / 0      | Leave: one backend                                                                                           |
| `crates/lyr-sources/src/network/windows.rs`            | 526 / 20     | Leave: read and watch, the shape of a platform source in this crate                                          |
| `crates/lyr-sources/src/bluetooth/windows.rs`          | 512 / 21     | Leave: one backend                                                                                           |
| `apps/lyr/src/clock_panel.rs`                          | 577 / 0      | Leave: one panel                                                                                             |
| `apps/lyr/src/custom.rs`                               | 513 / 0      | Leave: one runner and the script threads it drives                                                           |
| `crates/lyr-core/src/wifi_menu.rs`                     | 551 / 0      | Leave: one menu                                                                                              |
| `crates/lyr-core/src/bluetooth_menu.rs`                | 546 / 0      | Leave: one menu                                                                                              |
| `crates/lyr-config/src/waybar.rs`                      | 504 / 0      | Leave: one importer                                                                                          |

Every `.rs` file in the table with over 500 production lines was read in full,
except `bindings.rs`; `ci.yml` was read in part. The other files were skimmed by
their items and searches, and no other split was found in them.

### How `sources` splits

By source, as `lyr-sources` and `bar/` are laid out. `sources/audio.rs` holds
the audio request type, the retry wait and the shared `impl Commands`, and
`audio/linux.rs`, `audio/windows.rs` and `audio/macos.rs` hold each OS's task
and its own `impl Commands`. Each OS file needs one `#[cfg]`, on its `mod` line.
A source for Linux alone, such as the tray, is one file. `Commands` stays in
`sources.rs` with `Update`, `start`, `deliver` and the small parts: power,
media, the clock and the Windows foreground window. Nothing moves twice.

The cost: one such commit touches code for all three OSes, so no one machine can
prove it.

## Long functions

Every function of 100 lines or more, from the signature to the closing brace.
The last column is the slice that cuts it.

| Function                       | Lines | Cut at                                                                | Slice  |
| ------------------------------ | ----- | --------------------------------------------------------------------- | ------ |
| `App::event` (`bar/events.rs`) | 323   | route to a popup, tooltip window, bar sized, presses, opening         | 18     |
| `validate` (`lyr-config`)      | 228   | layout, ranges, formats per module, bindings and commands             | 19     |
| `centre::draw`                 | 209   | title row, do-not-disturb row, player card, history                   | 20     |
| `draw::build`                  | 196   | first the dispatch on orientation; then measure, place, draw          | 12, 21 |
| `toast::draw`                  | 186   | metrics, text, progress, buttons, picture                             | 20     |
| `audio_menu::draw`             | 186   | widths, tabs, settings rows, device rows                              | 22     |
| `bluetooth_menu::draw`         | 160   | header, switches, device rows                                         | 22     |
| `bar::run`                     | 155   | updates, requests and scripts, shell events, after the events         | 23     |
| `draw::vertical::build`        | 155   | lines and lengths, label box, button column                           | 21     |
| `linux::tray`                  | 150   | forwarding listings, a menu change, one request                       | 24     |
| `waybar::import`               | 147   | bar keys and zones, what is not carried, module keys, the file's text | 19     |
| `wifi_menu::draw`              | 134   | header, radio row, network rows                                       | 22     |
| `input::act`                   | 133   | the volume actions, the workspace actions                             | 23     |
| `sources::start`               | 113   | one start function for each OS                                        | 24     |

Left whole:

- `modules::content`: one arm per module.
- The toast stack's `draw`: one loop whose branches share the list, the regions
  and the place.
- `App::draw`: a tooltip loop, one call for each menu and a bar loop.
- `MenuPanel::event` and `ClockPanel::event`: one match on the event. The sizing
  they repeat goes in slice 26.
- `sources::macos::audio` and `windows_notifications`' `start`: one loop whose
  steps share its state.

## Names

No config key, CLI flag, subcommand or test breaks the naming rules, apart from
the points in decisions 2 and 3.

| Old                            | New                        | Kind                 | Users see it     |
| ------------------------------ | -------------------------- | -------------------- | ---------------- |
| `CI_USER_UID`                  | `LYR_CI_USER_UID`          | environment variable | no (CI only)     |
| `CI_USER_HOME`                 | `LYR_CI_USER_HOME`         | environment variable | no (CI only)     |
| `TAG` (step `env`)             | `LYR_TAG`                  | environment variable | no (CI only)     |
| `REPOSITORY` (step `env`)      | `LYR_REPOSITORY`           | environment variable | no (CI only)     |
| `MMAP_THRESHOLD`               | `MMAP_THRESHOLD_BYTES`     | constant             | no               |
| `AUDIO_RETRY_FIRST`            | `AUDIO_FIRST_RETRY_DELAY`  | constant             | no               |
| `AUDIO_RETRY_LONGEST`          | `AUDIO_MAX_RETRY_DELAY`    | constant             | no               |
| `MISS_RETRY`                   | `MISS_RETRY_DELAY`         | constant             | no               |
| `MAX_SIDE`                     | `MAX_SIDE_PIXELS`          | constant             | no               |
| `PICTURE_SIZE` (notifications) | `PICTURE_SIZE_PIXELS`      | constant             | no               |
| `ART_SIZE` (`mpris`)           | `ART_SIZE_PIXELS`          | constant             | no               |
| `TRAY_PICTURE_SIZE`            | `TRAY_PICTURE_SIZE_PIXELS` | constant             | no               |
| `ADAPTERS_BUFFER`              | `ADAPTERS_BUFFER_BYTES`    | constant             | no               |
| `TITLE_LENGTH`                 | `TITLE_CAPACITY`           | constant             | no               |
| `REASON_TEXT` (`wlan.rs`)      | `REASON_TEXT_CAPACITY`     | constant             | no               |
| `sway::HEADER_LENGTH`          | `HEADER_BYTES`             | public constant      | `lyr-wm` users   |
| `bluetooth_menu::PIN_LENGTH`   | `PIN_MAX_CHARS`            | public constant      | `lyr-core` users |

The last two are public in published crates, so each gets a `Breaking` changelog
entry. No config key or variable a user sets is renamed, so nothing old is
silently ignored. The CI variables must change in `ci.yml` and `hyprland-ci.sh`
together, or the script stops on its `:?` checks.

Names fixed outside stay: `WAYBAR_OUTPUT_NAME`, `CRCBL_ADAPTER`, `RUST_LOG`, the
`XDG_*`, `CARGO_*`, `VK_*`, `WLR_*` and `SYSTEMCTL_*` variables, D-Bus method
names and glibc's `M_*` names.

## Rust idiom

The shared lints are in the workspace and every member uses them. No `unwrap` on
input was found. What breaks the rules:

- **`allow` without a reason**, or where `expect` fits: 12, counted with
  `git grep -nE '\ballow\((clippy::|dead_code|unused|non_)' -- '*.rs'`. Nine are
  `cfg_attr` platform allows in `apps/lyr/src` with no reason. The two
  `too_many_arguments` in `notifications/linux.rs` fire wherever that file is
  built, so they become `expect` with a reason. The one on the generated
  `bindings` module stays an `allow` and gets a reason.
- **A lost `source`:** `ImportError::Json` holds a `serde_json::Error`, and the
  `Error` impl returns no `source`. Its `Display` already writes the inner text,
  so that goes when `source` arrives, or a chain says it twice. `import_waybar`
  in `main.rs` prints `to_string()` alone, so it must then print the chain.
- **Booleans side by side:** `sources::start` takes `replace_notifications` and
  `watch_wayland`, which become a struct of named options.
- **IDs without a type:** `WorkspaceId` is an alias of `i64`, and the workspace
  lists in `modules::Drawn`, `bar::window::Window` and `input::Bar` spell `i64`.
  Notification ids are bare `u32` through `lyr-core` and the app.
- **Home-made conversions:** `media::Status::from_name` and
  `tray::Status::parse` become `From<&str>`. `Module::from_name` becomes
  `FromStr`.
- **`unsafe` without its own comment:** nine blocks in `network/windows.rs`, in
  `walk` and `Watch::new`, rely on a shared `SAFETY` comment farther up.
- **Stale module docs:** the `lib.rs` docs of `lyr-config`, `lyr-core`,
  `lyr-render`, `lyr-shell` and `lyr-sources` still describe what is to come,
  and `sources.rs` says macOS has the battery alone.

Repeated code, fixed by slices 25 to 27:

- The Wi-Fi and Bluetooth menus draw the same header, field and answer buttons.
- "Resize the surface, or open it" is written five times: in `list_popup.rs`,
  `menu_panel.rs`, `clock_panel.rs`, `tooltips.rs` and `toasts.rs`.
- `let look = Look {` is written 16 times in the bar
  (`git grep -c 'let look = Look' -- apps/lyr/src`). `Look` borrows local
  closures, so no function can return one. The shared form is
  `with_look(theme, text, |look| …)`.

## Slices, in build order

Moves first, then cuts, then shared code, then renames, then idiom changes. No
slice needs a later one. A slice is one coder and one review; its commits are in
brackets, and each commit is one move, cut or rename.

A move is proven by comparing old and new lines, listing test names before and
after, and lint on every OS it can reach. It changes no behaviour and keeps the
old paths by re-export. A cut is proven by putting the pieces back and comparing
them with the old function, and by the tests that already cover it. Where none
does, the cut adds one first.

**[CI]** marks a slice that touches code gated to Windows or macOS, or the
workflow and its scripts, which only CI runs as they are. CI runs only on pull
requests, `main`, tags and by hand, so such a slice needs a CI run on its branch
before it lands. For `sources`, the `bar/` arms and `input::act`, CI proves that
the Windows and macOS code compiles and lints, no more: no test runs those
source threads or arms, and the only tests there cover the audio retry wait and
the notification helpers. The only check of its behaviour is the reviewer's: the
line comparison for a move, the reassembly for a cut, the diff otherwise.
`lyr-sources`' Windows code has tests that CI runs, such as the one over the
`unsafe` reads in `network/windows.rs`.

### Moves

1. `lyr-wm`: `hyprland/mod.rs`, `niri/mod.rs` and `sway/mod.rs` to `x.rs` (3).
2. **[CI]** `sources.rs`: audio, about 550 lines, to `sources/audio.rs` and
   `audio/{linux,windows,macos}.rs` (1).
3. **[CI]** `sources.rs`: bluetooth, about 430 lines, the same way, with
   `answer_first` and its test (1).
4. **[CI]** `sources.rs`: network and Wi-Fi, about 440 lines, the same way (1).
5. **[CI]** `sources.rs`: notifications into `sources/notifications.rs` and its
   OS files (1).
6. **[CI]** `sources/windows_notifications.rs`, with its tests, into
   `sources/notifications/windows.rs`, beside the Windows `impl Commands` that
   slice 5 put there (1).
7. `sources.rs`: tray to `sources/tray.rs`, then the Wayland watcher and its
   three tests to `sources/wayland.rs` (2).
8. **[CI]** `sources.rs`: workspaces, then battery, then power_profile (3).
9. **[CI]** `bar/events.rs`: the Bluetooth methods to `bar/bluetooth.rs`,
   `panel_event` and `centre_clicked` to `bar/clock_panel.rs`, `toast_clicked`,
   `sender_names`, `sender` and `activation_token` to `bar/toasts.rs`. Then cut
   the power menu's opening code out of `App::event` into its own method, and
   move it with `menu_event` to `bar/power_menu.rs` (5).
10. **[CI]** `bar.rs`: `toggle_bluetooth_menu`, `refresh_bluetooth_menu` and
    `bluetooth_failed` into `bar/bluetooth.rs`; `toggle_clock_panel` and
    `refresh_panel` into `bar/clock_panel.rs` (2).
11. `menu_panel.rs`: `Place`, `GAP`, `popup_anchor`, `placement`, `panel_desc`,
    `pressed_outside`, `logical` and their tests to `menu_panel/place.rs` (1).
12. `draw.rs`: cut `build` into the dispatch on orientation and a function for
    the horizontal layout, then move that function and `ModuleSize` to
    `draw/horizontal.rs` (2).
13. `lyr-config` `lib.rs`: `validate` and `check_placeholders` to `validate.rs`
    (1).
14. **[CI]** `modules.rs`: `Data` and its tests to `modules/data.rs` (1).
15. `tray/linux.rs`: `Watcher`, `Served` and `serve` to `tray/linux/watcher.rs`
    (1).
16. `icons.rs`: `learn_icon_theme`, the portal proxy and `gtk_icon_theme` with
    what they use to `icons/theme.rs` (1).
17. `notifications/linux.rs`: the proxy, `notify` and `notify_session` to
    `notifications/linux/client.rs` (1).

### Cuts

18. `App::event` (1).
19. `validate`, then `waybar::import` (2).
20. `centre::draw`, then `toast::draw` (2).
21. The horizontal layout from slice 12, then `draw::vertical::build` (2).
22. The `draw` of the audio, Bluetooth and Wi-Fi menus (3).
23. **[CI]** `bar::run`, then `input::act` (2).
24. **[CI]** `linux::tray`, then `sources::start` (2).

### Shared code

25. The header both menus draw becomes one function in `lyr_core::menu`. It
    takes the text, its colour, the field's text and the answers. Needs slice 22
    (1).
26. One function resizes or opens a window's surface, for all five, as an
    associated function of `Surface` in `crates/lyr-render/src/surface.rs`. Then
    the four `Size` to `LogicalSize` helpers (`logical` in `menu_panel.rs` and
    `toasts.rs`, `logical_size` in `list_popup.rs` and `tooltips.rs`) become the
    one in `menu_panel/place.rs` (2).
27. `with_look` builds `Look` in one place (1).

The existing draw and panel tests must show the same items and regions.

### Renames

Each commit updates the docs that cite the name. A pair of names that goes
together (the CI user, the step `env`, the audio retry) is one commit.

28. **[CI]** The CI environment variables (2).
29. **[CI]** The private constants (10).
30. `HEADER_LENGTH` and `PIN_LENGTH`, with their `Breaking` entries (2).

### Idiom

31. **[CI]** The `allow`s, then a `SAFETY` comment on each block in
    `network/windows.rs` (2). Only each OS's CI job can say whether an `expect`
    is fulfilled there.
32. `ImportError` returns its `source`, with a test that fails without it; then
    the conversion traits (2).
33. **[CI]** `sources::start` takes its options by name (1).
34. **[CI]** `WorkspaceId`, then notification ids, become newtypes. The D-Bus
    interface keeps its `u32` (2).
35. The stale module docs; and, if the owner agrees to decisions 2 and 3, the
    exceptions in the project section of `AGENTS.md` (2).

The id newtypes and the conversion traits change public API, so slices 32 and 34
add `Breaking` entries.

## What breaks silently here

- **Exact test names** in `ci.yml`, `run-hyprland-e2e.sh` and `CONTRIBUTING.md`
  name `lyr-render`, `lyr-wm` and `lyr-config` tests. No slice moves one of
  those tests to another module path.
- **Test counts:** a forgotten `mod x;` drops tests and stays green. Inline
  tests move with their code, so their paths change and their names must not.
- **`cfg`:** an OS file takes its `#[cfg]` on the `mod` line. A move keeps a
  method's own `cfg` even where that line makes it redundant; dropping it is a
  commit of its own, not counted above.
- **Log targets** follow module paths. `lyr::sources::linux`,
  `lyr::sources::windows`, `lyr::sources::macos` and
  `lyr::sources::windows_notifications` stop holding what they held, so a
  `RUST_LOG` filter on one of them goes quiet for it. A filter on `lyr::sources`
  still matches.
- **Relative paths:** `include_str!("defaults.toml")` stays in `lib.rs`.
  `env!("CARGO_MANIFEST_DIR")` paths in `modules/snapshots.rs`, `surface.rs` and
  `windows_bindings.rs` point at files that do not move.
- **Docs that name files:** items under `docs/backlog/` cite files such as
  `sources.rs`, `bar/events.rs`, `bar/requests.rs` and `modules.rs`. Each move
  searches `docs/` for the moved files and symbols.
- **Comments that say "above" or "below"**, such as `sources.rs`'s module doc on
  its `windows` module.

## Checks

- Per slice: `cargo fmt --all -- --check`, clippy and `cargo nextest run` for
  the crates touched. For Windows and macOS code, clippy with
  `--target x86_64-pc-windows-gnu` or `aarch64-apple-darwin` where installed.
- Before a push: the list under "This project" in `AGENTS.md`.
- For a **[CI]** slice: a CI run on its branch, by pull request or by hand,
  before it lands.
- Only CI proves: the Windows and macOS builds and tests, the generated bindings
  check, the sway and Hyprland suites, the reference image, the smoke runs, the
  leak guard and `ci.yml` itself.
- Slice 28 needs a run by hand, as pull requests skip the release jobs. It
  proves the Hyprland job and `rehearse-release`. The `LYR_TAG` of the tag-only
  `preflight` step and `publish-crates` job is proven only by a real tag.

## Order against other work

- The branches `crcbl-mixer` and `crcbl-shared-gpu` have no commits that `main`
  lacks.
- The open pull requests are dependency bumps and touch `Cargo.toml` and
  `Cargo.lock` only. A `windows-sys` or `windows-bindgen` bump can need code
  changes, so it does not run beside a slice on a Windows file.
- [Starting only the layout's sources](../backlog/sources-by-layout.md) would
  reshape how sources start. Slices 2 to 8 land first.
- The `crcbl` seams for [audio](../backlog/macos-audio-on-crcbl-mixer.md) and
  [notifications](../backlog/crcbl-notification-seam.md) would replace
  `sources/audio/macos.rs`, `lyr-sources`' `audio/macos.rs` and much of
  `notifications/linux.rs`. Whichever comes first, do not run them together.
- No other plan moves these files.

## Left alone

- The files marked "leave" in the survey, and the functions left whole.
- `run-hyprland-e2e.sh` (460 lines) and `defaults.toml`: one job each.
- `window_gone`: one well-named `bool`, not several.
- `log::MAX_BYTES` and `MAX_FILE_BYTES` already name their unit, and `SHORTEST`
  is a `Duration`.
- Three behaviour bugs, which are fixes from the backlog and not part of this
  plan:
  [the macOS 0 % volume and the GPU choice](../backlog/small-platform-bugs.md)
  under a state directory that is not UTF-8, and
  [the icon reads](../backlog/notification-picture-read-can-hang-sources.md)
  that can hang every Linux source.

## Decisions for the owner

1. **`ci.yml` (1,093 lines, CI and release).** Keep it, or move the release jobs
   to a reusable workflow that `ci.yml` calls. Recommendation (not an answer):
   keep it. The jobs share one `needs` graph, and it is near the limit, not past
   1,500.
2. **`interval` and `restart_interval`** are seconds with no unit in the name,
   and `AGENTS.md` says to rename such names. Keep them as an exception, or
   rename to `interval_secs` and `restart_interval_secs`. Recommendation (not an
   answer): keep, as they are waybar's keys and `lyr import-waybar` carries
   them. A rename would be breaking; an old key is refused, not ignored.
3. **Sizes in pixels** (`bar.height`, the `theme` sizes, `tray.icon_size`, the
   layout constants) have no unit in the name, against the same rule. Keep them
   as an exception, or add one. Recommendation (not an answer): keep, as lengths
   are documented as logical pixels.
4. **ID newtypes** (slice 34). Both, workspaces only, or neither. Recommendation
   (not an answer): both, as the rules ask; the notification one is the larger
   change.
