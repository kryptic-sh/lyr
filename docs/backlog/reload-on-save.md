# Reload the config when its file is saved?

2026-10-15

lyr reloads on `lyr reload` only. The design also reloaded on save, which needs
a file watcher; `notify` is the usual crate and new to lyr.

- Add `notify` and watch the config file.
- Keep `lyr reload` only.

Recommendation (not an answer): keep `lyr reload`; the control socket already
carries it, and watching adds a dependency.
