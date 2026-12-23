# Release paths nobody has run

2026-12-14

- A full re-run of a release should fail at `github-release`
  ([release](../release.md#recovering-a-release)). Not tried. "Re-run failed
  jobs" has recovered two releases (v0.1.0 and v0.8.0).
- `tag-release-status` runs only on a `push` of a tag, so a release re-run by
  `workflow_dispatch` from a tag gets no verdict job. tmxr has the same gap.
