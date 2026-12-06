use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use forge_cli::VERSION;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn forge(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_forge"))
        .args(args)
        .output()
        .expect("forge should start")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn version_prints_the_package_version() {
    let output = forge(&["--version"]);

    assert!(output.status.success());
    assert_eq!(stdout(&output).trim(), format!("forge {VERSION}"));
}

#[test]
fn help_lists_the_options() {
    let output = forge(&["--help"]);

    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains("Usage:"));
    assert!(text.contains("--format"));
    assert!(text.contains("--check"));
}

#[test]
fn list_checks_names_every_check() {
    let output = forge(&["--list-checks"]);

    assert!(output.status.success());
    let text = stdout(&output);

    for check in forge_cli::Check::ALL {
        assert!(text.contains(check.id()), "missing {}", check.id());
    }
}

#[test]
fn clean_tree_exits_zero() {
    let root = fixture("clean");
    let output = forge(&[root.to_str().unwrap()]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("0 findings"));
}

#[test]
fn broken_tree_reports_every_source_check() {
    let root = fixture("broken");
    let output = forge(&[root.to_str().unwrap()]);
    let text = stdout(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(text.contains("brace-depth"), "{text}");
    assert!(text.contains("duplicate-fn"), "{text}");
    assert!(text.contains("enum-discriminants"), "{text}");
}

#[test]
fn json_output_has_the_documented_fields() {
    let root = fixture("broken");
    let output = forge(&["--format", "json", root.to_str().unwrap()]);
    let text = stdout(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(text.contains("\"version\""), "{text}");
    assert!(text.contains("\"findings\""), "{text}");
    assert!(text.contains("\"summary\""), "{text}");
    assert!(text.contains("\"check\": \"brace-depth\""), "{text}");
}

#[test]
fn github_format_emits_annotations() {
    let root = fixture("broken");
    let output = forge(&["--format", "github", root.to_str().unwrap()]);
    let text = stdout(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(text.contains("::error file="), "{text}");
    assert!(text.contains(",title=brace-depth::"), "{text}");
    assert!(text.contains("Soroban Merge Guard:"), "{text}");
}

#[test]
fn orphan_module_is_reported() {
    let root = fixture("orphan");
    let output = forge(&["--check", "orphan-modules", root.to_str().unwrap()]);
    let text = stdout(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(text.contains("forgotten.rs"), "{text}");
    assert!(!text.contains("declared.rs"), "{text}");
}

#[test]
fn check_filter_runs_only_the_requested_check() {
    let root = fixture("broken");
    let output = forge(&["--check", "duplicate-fn", root.to_str().unwrap()]);
    let text = stdout(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(text.contains("duplicate-fn"), "{text}");
    assert!(!text.contains("brace-depth"), "{text}");
    assert!(!text.contains("enum-discriminants"), "{text}");
}

#[test]
fn unknown_check_is_a_usage_error() {
    let output = forge(&["--check", "not-a-check"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("unknown check"));
}

#[test]
fn missing_path_is_a_usage_error() {
    let output = forge(&["definitely-not-a-directory"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("does not exist"));
}

// Test 1: Ensure forge correctly reads and analyzes source code from standard input.
#[test]
fn stdin_reads_source() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_forge"))
        .args(["--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("forge should start");

    let mut stdin = child.stdin.take().expect("stdin should be piped");
    stdin.write_all(b"fn main() {").expect("write to stdin");
    drop(stdin);

    let output = child.wait_with_output().expect("wait for output");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("<stdin>:1"));
}

// Test 2: Ensure the --stdin-name flag correctly overrides the default virtual file name.
#[test]
fn stdin_name_sets_virtual_file() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_forge"))
        .args(["--stdin", "--stdin-name", "custom.rs"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("forge should start");

    let mut stdin = child.stdin.take().expect("stdin should be piped");
    stdin.write_all(b"fn main() {").expect("write to stdin");
    drop(stdin);

    let output = child.wait_with_output().expect("wait for output");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("custom.rs"));
}

// Test 3: Ensure combining --stdin with positional paths results in a usage error.
#[test]
fn stdin_with_paths_exits_two() {
    let output = Command::new(env!("CARGO_BIN_EXE_forge"))
        .args(["--stdin", "src/main.rs"])
        .output()
        .expect("forge should run");

    assert_eq!(output.status.code(), Some(2));
}
