# Settle where the publish secrets live

2026-12-14

`publish-crates`, `aur-bin`, `brew-tap` and `scoop-bucket` run in the `release`
environment, which has a `v*` tag policy and holds no secrets, and the
repository has none, so they read the organisation's `CARGO_REGISTRY_TOKEN`,
`AUR_SSH_KEY`, `BREW_SSH_KEY` and `SCOOP_SSH_KEY` (`gh api`, 2026-12-23). The
owner is asked once for all repositories, because two recorded decisions
contradict each other. It is neither decided nor done.

- **Move them into the `release` environment** (decided 2026-12-13): only a job
  that names it reads them. The owner, who holds the values, sets each with
  `gh secret set <NAME> --env release -R kryptic-sh/lyr`.
- **Keep them on the organisation** (decided 2026-12-18): keys are rotated in
  one place for all repositories.

No recommendation: the question is which of the two recorded decisions stands.
