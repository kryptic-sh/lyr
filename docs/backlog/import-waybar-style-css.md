# `lyr import-waybar`: carry `style.css` into the theme?

2026-10-20

The importer reads `config.jsonc` only. Mapping `style.css` means parsing CSS
and choosing which of waybar's selectors (`#battery`, `window#waybar`, `.module`
and so on) stand for which `[theme]` key.

- Add a CSS parser (`cssparser` or `lightningcss`, new dependencies).
- Hand-write a reader for the declarations the dotfiles' file used, which would
  misread anything else.
- Leave the theme to the defaults.

Recommendation (not an answer): leave it; `defaults.toml`'s theme already holds
the values of the dotfiles' `style.css`.
