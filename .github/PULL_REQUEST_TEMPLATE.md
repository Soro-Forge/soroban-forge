## What

Describe the change in two or three sentences.

## Why

What failure does this prevent, or what contributor problem does it solve? Link
the issue with `Closes #N`.

## Scope

- [ ] A single check crate under `tools/v1/analysis/`
- [ ] The runner under `tools/v1/reporting/`
- [ ] The action or release tooling
- [ ] Documentation
- [ ] Tests or CI

## Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test --all`
- [ ] New behaviour has a test and a fixture
- [ ] Files changed are limited to the folder named in the issue

## Notes for review

Anything a reviewer should know, including false-positive risks for a new
check.
