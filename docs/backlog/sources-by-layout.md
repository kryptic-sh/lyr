# Sources run whether or not the layout shows their module

2026-10-15

Every source the platform has starts at launch, so a hidden module's source
still wakes the bar on its changes. Start only the sources the layout shows, and
have a reload that needs another say a restart starts it. The notification
daemon and the power menu stay up regardless, since toasts and Log out do not
depend on a module.

The design went further: each source its own abortable task (Linux runs them in
one `tokio::join!`) with request channels made again on each start, so a reload
could start and stop them on all three platforms.
[The refactor plan](../plan/18-refactor.md) wants its moves of `sources.rs`
landed first.
