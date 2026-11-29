# Roadmap

## 0.1.0: four independent checks

- [x] `brace-depth`
- [x] `duplicate-fn`
- [x] `orphan-modules`
- [x] `enum-discriminants`
- [x] A workspace that keeps each check in its own crate

## 0.2.0: run the checks without writing Rust

- [x] `forge` CLI with a directory walk and text output
- [x] JSON output
- [x] GitHub workflow annotations
- [x] Composite action
- [x] Linux, Windows and macOS tests
- [ ] Prebuilt binaries for the action
- [ ] Baseline support for existing findings

## 0.3.0: the checks the case study asked for

- [ ] `merge-markers`
- [ ] `module-roots`
- [ ] `repeated-declarations`
- [ ] `file-size`
- [ ] `symbol-length`
- [ ] A finding format shared by every check

## 0.4.0: Soroban-specific checks

- [ ] `test-in-src`
- [ ] `missing-contractimpl`
- [ ] `duplicate-contracttype`
- [ ] `contracterror-u32`
- [ ] `panic-in-contract`, off by default

## Later

- SARIF output and code scanning
- Fuzz targets for every check
- A check template generator
- A published crate per check
