# Soroban Forge

Static analysis and repository-health tooling for [Soroban](https://developers.stellar.org/docs/build/smart-contracts/overview) smart contract projects.

> **Name note:** This project is not affiliated with [soroban-forge-labs/soroban-forge](https://github.com/soroban-forge-labs/soroban-forge), an approved Stellar Wave project with a similar name. They are separate projects with separate maintainers.

Soroban Forge catches a specific and under-served class of defect: **damage introduced by the merge itself, not by any individual contributor's code.**

## Why this exists

High-velocity Soroban repositories, especially those running open-source campaigns with dozens of parallel contributors, accumulate a failure mode that ordinary tooling misses.

When a conflicted merge is resolved badly, the result is frequently not a syntax error at the conflict site. It is a file that is *structurally* wrong in ways that only surface much later:

- the same function defined twice inside one `impl` block, with the two bodies interleaved
- an `impl` block that is never closed, so every subsequent function silently nests inside it
- brace depth that drifts upward and never returns to zero
- test modules that exist on disk but are absent from `mod.rs`, so they never compile and never run
- error enum variants that collide on the same discriminant

`cargo fmt` reports `this file contains an unclosed delimiter` and stops. `cargo clippy` cannot run at all. The compiler points at the *end* of the file, thousands of lines from the actual divergence. Bisecting by hand takes hours.

These are not hypothetical. Every check in this repository is derived from a real corruption event observed in a production Soroban codebase, where a single bad merge silently duplicated eighteen functions and left the crate uncompilable for days while contributors continued to open pull requests against it.

## What it does

Soroban Forge analyses Rust source as text, so it works on files that **do not compile**, which is precisely when you need it most. Every existing Rust tool in the ecosystem requires a parseable file.

Each check is an independent tool. Each reports the exact line where structure diverges, not where the compiler eventually gave up.

## Checks

| Check | Detects | Layer of the failure |
| --- | --- | --- |
| [`brace-depth`](tools/v1/analysis/brace-depth) | Unclosed and unmatched braces, reported at the line that opened them | The parse error itself |
| [`duplicate-fn`](tools/v1/analysis/duplicate-fn) | Functions defined more than once within a single block | What the bad merge actually did |
| [`orphan-modules`](tools/v1/analysis/orphan-modules) | Test files on disk that no `mod` declaration references | Tests that silently never run |
| [`enum-discriminants`](tools/v1/analysis/enum-discriminants) | Enum variants resolving to the same discriminant value | Defects hidden behind the parse error |

Each is a library crate exposing a pure function over source text. None of them depend on one another.

## Run it

```bash
cargo run --quiet -p forge-cli --bin forge -- .
```

```text
src/lib.rs:42: brace-depth: brace depth ends at 2; the `{` opened here was never closed
src/lib.rs:17: duplicate-fn: function `settle` is defined 2 times at lines 17, 88
2 findings in 37 files
```

Exit code `0` means clean, `1` means findings, `2` means the run could not
start. Use `--format json` for machine output and `--check <name>` to run one
check. See [`docs/CLI.md`](docs/CLI.md) for every option.

## Use it in CI

```yaml
name: forge
on: [pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: Soro-Forge/soroban-forge@v1
        with:
          path: contracts
```

The action annotates each finding on the pull request diff. It does not need
the repository to compile.

## Status

Early development, and honest about it. Four checks are merged and the CLI and
GitHub Action wrappers are in this release. The next work is prebuilt action
binaries, `#[path]` support in orphan detection, and a baseline mode for
existing findings.

The [open issues](https://github.com/Soro-Forge/soroban-forge/issues) are the roadmap. Several are marked good first issue.

This repository is prepared for Stellar Wave but is not enrolled yet. Issues labelled `wave` are candidates for a future round. They are not part of the official program, and no Wave points or rewards apply until the repository is approved and the Drips bot labels issues `Stellar Wave`. See [`docs/WAVE.md`](docs/WAVE.md) for the current status and the application checklist.

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the repository layout and [`CONTRIBUTING.md`](CONTRIBUTING.md) if you would like to build a check. Brand assets live in [`brand/`](brand).

## Licence

[MIT](LICENSE)
