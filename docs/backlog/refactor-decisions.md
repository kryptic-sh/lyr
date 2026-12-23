# The refactor plan's four decisions

2026-12-23

[The refactor plan](../plan/18-refactor.md#decisions-for-the-owner) gives each
with its reason:

- `ci.yml`'s size: keep it, or move the release jobs to a reusable workflow.
- `interval` and `restart_interval`: keep the names, or add the unit.
- Pixel sizes: keep the names, or add the unit.
- Id newtypes: both, workspaces only, or neither.

Recommendation (not an answer): the plan's own for each, keep, keep, keep and
both, for the reasons it states.
