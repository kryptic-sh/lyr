# Config

The keys are in [the README](../README.md#configuration) and `lyr-config`'s
schema, the values in [`defaults.toml`](../crates/lyr-config/src/defaults.toml).
This is what neither says.

## Choices

- TOML (house style), loaded with `hjkl-config`. The embedded defaults are a
  hand-made port of the owner's waybar setup, so lyr with no file is that bar.
- An unsupported module is refused when the config loads, like an unknown key,
  and the bar does not start;
  [skipping it instead is open](backlog/modules-a-platform-cannot-run.md).
- Like tmxr's, a config file is code: its `exec` commands run as the user
  ([SECURITY.md](../SECURITY.md)).
- A format cannot drop the literal text around an empty placeholder. The one
  case that came up, a battery with no power reading, shows 0 W, as waybar does.
- A reload redraws everything and reshapes the bars only when `[bar]` changed;
  [watching the file](backlog/reload-on-save.md) and
  [starting only the sources the layout shows](backlog/sources-by-layout.md) are
  not built.

## Side bars

`position = "left"` or `"right"` is waybar's vertical bar: the zones run top to
bottom, and where they meet the modules nearest the centre are dropped whole,
since an icon-only form saves no length (a horizontal bar drops text first).
Text stays horizontal. The default `width` fits the default clock's date and
time on a line each. macOS reserves no space for one, so a panel lies over it.

## Custom modules

waybar's `custom/<name>` (`waybar-custom(5)`, read at `33485c8`, 2026-10-15),
with its keys in snake case and `format-icons` as `icons`. The hide and tooltip
rules follow waybar's `custom.cpp` from memory
([to check](backlog/custom-module-gaps.md)). What differs:

- lyr has no CSS: `colours` maps a class to the label's colour, the first of the
  script's classes listed there winning.
- Pango markup is dropped and its entities decoded, so the words show and their
  styling does not.
- `lyr signal <N>` is the trigger on every platform, in place of `SIGRTMIN+N`
  ([not built](backlog/custom-modules-sigrtmin.md)), so a script that runs
  `pkill -RTMIN+N waybar` changes to `lyr signal N`.
- A binding re-runs a script as soon as its command started, as waybar does, not
  once it finished. A click does nothing to a continuous script that is running;
  one while it waits out `restart_interval` starts it at once.
- On Unix a script's process group gets `SIGTERM` through `kill(1)`, since lyr
  links no libc binding. A finished run's leftover background processes are
  killed on Windows when the next run starts, and left on Unix.

`rotate` (a side bar's text stays horizontal), `menu`, `menu_file` and
`menu_actions` (which would mean parsing GtkBuilder XML) are
[left out for now](backlog/provisional-defaults.md). The rest of what is missing
or open is in the [backlog](backlog/custom-module-gaps.md).

## From waybar

`lyr import-waybar FILE` converts a `config.jsonc`, listing what it cannot
carry. On the dotfiles' file (2026-10-20) every carried glyph, format and icon
table matched `defaults.toml`, the differences being `on-click` commands that
lyr's built-ins replace. `style.css` is
[not read](backlog/import-waybar-style-css.md). waybar's `cpu`, `memory` and
`disk` modules are not planned: the dotfiles define them in no zone.
