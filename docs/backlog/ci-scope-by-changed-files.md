# Scope pull-request CI to what changed

2026-11-28

Asked by the owner (2026-11-28): a pull request runs every job whatever files it
touches; run only those whose inputs changed. Not started.

How, with no new dependency: a first job lists the changed files against the
base (`git diff --name-only`) and maps them to jobs, and the others read its
outputs in `if:`. `.github/`, `Cargo.lock` and `rust-toolchain.toml` select
everything; a changed crate selects its reverse dependencies too. A path-filter
action such as `dorny/paths-filter` would be a new dependency, the owner's call.
tmxr's `ci-scope.py` is the model.

Keep: pushes to `main`, tags and scheduled runs run everything. A skipped job
says why in the run summary. A job skipped by `if:` reports as skipped, so
`github-release`'s `needs` and `ci-result` (`ci-verdict` fails a skipped job
unless `allow-skipped` names it) must tolerate it.
