# Require `CI result` on `main`?

2026-12-14

`ci-result` (the job named `CI result`, `ci-verdict` over every check job) is
the one check meant to be required. Nothing requires it: `main` has no branch
protection, and its ruleset only forbids deletion and non-fast-forward pushes
(`gh api repos/kryptic-sh/lyr/rules/branches/main`, 2026-12-23). The setting is
the owner's.

- Require it: a push of a commit that has not passed it is refused.
- Leave it unrequired.

Recommendation (not an answer): leave it unrequired while work is pushed
straight to `main`; `ci.yml` runs on that push, so the commit cannot have passed
beforehand unless it ran on another branch first.
