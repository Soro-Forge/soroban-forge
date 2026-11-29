# Changelog

## [Unreleased]

No unreleased changes.

## [0.1.0] - 2026-11-29

### Added

- `forge` command line runner with text, JSON and GitHub output formats.
- `--check`, `--format`, `--ignore`, `--list-checks`, `--version` and `--help`.
- Composite GitHub Action that builds the runner and annotates the pull request
  diff.
- Windows and macOS test jobs alongside Linux.
- Issue templates, pull request template, CODEOWNERS, dependabot and editor
  configuration.
- `brace-depth`: unbalanced braces reported at the opening line.
- `duplicate-fn`: functions defined twice in one block.
- `orphan-modules`: files that no `mod` declaration references.
- `enum-discriminants`: variants resolving to the same discriminant.
- A workspace layout that keeps every check independent.
- MIT license.

### Changed

- README and architecture notes describe the runner and the action.
- The action reference is `v1`.
