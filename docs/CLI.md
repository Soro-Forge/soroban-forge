# Command line

`forge` runs every check over a source tree and reports the exact line where
structure diverges.

## Install

From a clone:

```bash
cargo install --path tools/v1/reporting/forge-cli
```

Or run it without installing:

```bash
cargo run --quiet -p forge-cli --bin forge -- .
```

## Usage

```text
forge [OPTIONS] [PATH]...
```

`PATH` may be a file or a directory. With no path, the current directory is
checked. Directories are walked recursively. `target`, `node_modules`, `.git`,
`.hg`, `.svn`, `.idea` and `.vscode` are skipped, and symlinks are not followed.

```bash
forge .
forge src/lib.rs
forge --check duplicate-fn --check enum-discriminants contracts/
forge --format json . > forge.json
```

## Options

| Option | Meaning |
| --- | --- |
| `--check <NAME>` | Run only this check. Repeatable. `all` restores every check. |
| `--format <FORMAT>` | `text` (default), `json`, or `github`. |
| `--ignore <NAME>` | Skip a directory name. Repeatable. |
| `--list-checks` | Print the check identifiers and descriptions. |
| `-h`, `--help` | Print usage. |
| `-V`, `--version` | Print the version. |

## Output

Text, one finding per line:

```text
src/lib.rs:42: brace-depth: brace depth ends at 2; the `{` opened here was never closed
src/lib.rs:17: duplicate-fn: function `settle` is defined 2 times at lines 17, 88
src/errors.rs:9: enum-discriminants: `Error` variants BadInput, BadAmount share discriminant 4
src/funding_events.rs:1: orphan-modules: `funding_events.rs` is not declared by `mod.rs`
4 findings in 37 files
```

JSON:

```json
{
  "version": "0.1.0",
  "files": 37,
  "findings": [
    {
      "check": "brace-depth",
      "file": "src/lib.rs",
      "line": 42,
      "message": "brace depth ends at 2; the `{` opened here was never closed"
    }
  ],
  "summary": { "findings": 1 }
}
```

`github` emits one `::error` workflow command per finding, so GitHub annotates
the pull request diff, followed by a plain summary line.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | No findings. |
| `1` | Findings. |
| `2` | Usage error or a path that could not be read. |

## How orphan detection chooses declarations

Rust only compiles a file that a `mod` declaration reaches. For each directory
that contains Rust files, the runner uses the first of `mod.rs`, `lib.rs` or
`main.rs` as the declaration file, then reports sibling files that it never
declares. A directory with none of those three files is skipped, because there
is no single file whose declarations cover it.

This is intentionally conservative. A file declared with `#[path]` from a
different directory is reported until the runner learns about `#[path]`. That
limitation is tracked as an issue rather than hidden.

## Use in CI

```yaml
name: forge
on: [pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: Soro-Forge/soroban-merge-guard@v1
        with:
          path: contracts
```

The action builds the CLI from the action checkout and annotates the diff. It
does not need the repository to compile, which is the point: the checks are for
the moment when `cargo` cannot run.
