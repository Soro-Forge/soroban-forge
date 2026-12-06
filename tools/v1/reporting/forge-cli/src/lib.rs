//! Runner for the Soroban Merge Guard checks.
//!
//! The individual checks are independent library crates. This crate walks a
//! tree, feeds each file to the checks that operate on a single source file,
//! runs the module check once per directory, and renders the result as text or
//! JSON.
//!
//! Discovery is deliberately conservative: `target`, `node_modules` and
//! version-control directories are skipped, symlinks are not followed, and
//! only files ending in `.rs` are read.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The package version, taken from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Directories that are never searched.
const DEFAULT_IGNORES: &[&str] = &[
    "target",
    "node_modules",
    ".git",
    ".hg",
    ".svn",
    ".idea",
    ".vscode",
];

/// One of the checks shipped with Soroban Merge Guard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Check {
    /// Unbalanced brace depth.
    BraceDepth,
    /// A function defined twice inside one block.
    DuplicateFn,
    /// Two enum variants resolving to the same discriminant.
    EnumDiscriminants,
    /// A source file that no module declaration references.
    OrphanModules,
}

impl Check {
    /// Every check, in the order they are documented.
    pub const ALL: [Check; 4] = [
        Check::BraceDepth,
        Check::DuplicateFn,
        Check::EnumDiscriminants,
        Check::OrphanModules,
    ];

    /// The stable identifier used on the command line and in JSON output.
    pub fn id(self) -> &'static str {
        match self {
            Check::BraceDepth => "brace-depth",
            Check::DuplicateFn => "duplicate-fn",
            Check::EnumDiscriminants => "enum-discriminants",
            Check::OrphanModules => "orphan-modules",
        }
    }

    /// A one line description for `--list-checks`.
    pub fn description(self) -> &'static str {
        match self {
            Check::BraceDepth => "unclosed and unmatched braces, reported at the opening line",
            Check::DuplicateFn => "functions defined more than once within one block",
            Check::EnumDiscriminants => "enum variants resolving to the same discriminant",
            Check::OrphanModules => "source files that no module declaration references",
        }
    }

    /// Parses a check identifier.
    pub fn parse(value: &str) -> Option<Check> {
        Check::ALL.iter().copied().find(|check| check.id() == value)
    }
}

impl fmt::Display for Check {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.id())
    }
}

/// A single problem found in a source tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The check that produced the finding.
    pub check: Check,
    /// The file the finding belongs to.
    pub file: PathBuf,
    /// Line number, counting from one.
    pub line: usize,
    /// Human readable explanation.
    pub message: String,
}

/// How a run should behave.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Checks to run. An empty vector means every check.
    pub checks: Vec<Check>,
    /// Extra directory names to skip, in addition to [`DEFAULT_IGNORES`].
    pub ignore: Vec<String>,
}

impl Options {
    fn runs(&self, check: Check) -> bool {
        self.checks.is_empty() || self.checks.contains(&check)
    }

    fn ignores(&self, name: &str) -> bool {
        DEFAULT_IGNORES.contains(&name) || self.ignore.iter().any(|ignored| ignored == name)
    }
}

/// The result of one run.
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// Number of Rust files that were read.
    pub files: usize,
    /// Findings, sorted by file, then line, then check.
    pub findings: Vec<Finding>,
}

impl Report {
    /// True when the run produced no findings.
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty()
    }
}

/// A failure that prevents a run from producing a report.
#[derive(Debug)]
pub enum Error {
    /// A root passed on the command line does not exist.
    MissingRoot(PathBuf),
    /// A file or directory could not be read.
    Io(PathBuf, io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::MissingRoot(path) => {
                write!(formatter, "{} does not exist", path.display())
            }
            Error::Io(path, error) => {
                write!(formatter, "could not read {}: {error}", path.display())
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::MissingRoot(_) => None,
            Error::Io(_, error) => Some(error),
        }
    }
}

/// Runs the selected checks over every root.
pub fn run(roots: &[PathBuf], options: &Options) -> Result<Report, Error> {
    let mut files = Vec::new();

    for root in roots {
        if !root.exists() {
            return Err(Error::MissingRoot(root.clone()));
        }

        collect(root, options, &mut files)?;
    }

    files.sort();
    files.dedup();

    let mut report = Report {
        files: files.len(),
        findings: Vec::new(),
    };

    for file in &files {
        let source = read(file)?;
        check_source(file, &source, options, &mut report.findings);
    }

    if options.runs(Check::OrphanModules) {
        check_orphans(&files, &mut report.findings)?;
    }

    report.findings.sort_by(|left, right| {
        left.file
            .cmp(&right.file)
            .then(left.line.cmp(&right.line))
            .then(left.check.cmp(&right.check))
    });

    Ok(report)
}

/// Runs the single-file checks over a source string from stdin.
pub fn run_stdin(content: &str, name: &str, options: &Options) -> Result<Report, Error> {
    let mut report = Report {
        files: 1,
        findings: Vec::new(),
    };

    let path = PathBuf::from(name);

    // Run the single-file checks
    check_source(&path, content, options, &mut report.findings);

    // Note: check_orphans is intentionally skipped.
    // The issue criteria state that orphan detection is bypassed in stdin mode
    // because it requires directory context.

    // Sort findings (same as the original `run` function)
    report.findings.sort_by(|left, right| {
        left.file
            .cmp(&right.file)
            .then(left.line.cmp(&right.line))
            .then(left.check.cmp(&right.check))
    });

    Ok(report)
}

fn collect(path: &Path, options: &Options, files: &mut Vec<PathBuf>) -> Result<(), Error> {
    if path.is_file() {
        if is_rust(path) {
            files.push(path.to_path_buf());
        }
        return Ok(());
    }

    let mut entries: Vec<PathBuf> = fs::read_dir(path)
        .map_err(|error| Error::Io(path.to_path_buf(), error))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .collect();

    entries.sort();

    for entry in entries {
        let name = match entry.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => continue,
        };

        if entry.is_dir() {
            if options.ignores(&name) {
                continue;
            }

            collect(&entry, options, files)?;
        } else if is_rust(&entry) {
            files.push(entry);
        }
    }

    Ok(())
}

fn is_rust(path: &Path) -> bool {
    path.extension()
        .map(|extension| extension.eq_ignore_ascii_case("rs"))
        .unwrap_or(false)
}

fn read(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|error| Error::Io(path.to_path_buf(), error))
}

fn check_source(path: &Path, source: &str, options: &Options, findings: &mut Vec<Finding>) {
    if options.runs(Check::BraceDepth) {
        for finding in brace_depth::analyze(source) {
            findings.push(Finding {
                check: Check::BraceDepth,
                file: path.to_path_buf(),
                line: finding.line,
                message: finding.message,
            });
        }
    }

    if options.runs(Check::DuplicateFn) {
        for duplicate in duplicate_fn::analyze(source) {
            let line = duplicate.lines.first().copied().unwrap_or(1);
            let lines = join_lines(&duplicate.lines);

            findings.push(Finding {
                check: Check::DuplicateFn,
                file: path.to_path_buf(),
                line,
                message: format!(
                    "function `{}` is defined {} times at lines {lines}",
                    duplicate.name,
                    duplicate.lines.len()
                ),
            });
        }
    }

    if options.runs(Check::EnumDiscriminants) {
        for collision in enum_discriminants::analyze(source) {
            let line = collision.lines.first().copied().unwrap_or(1);

            findings.push(Finding {
                check: Check::EnumDiscriminants,
                file: path.to_path_buf(),
                line,
                message: format!(
                    "`{}` variants {} share discriminant {}",
                    collision.enum_name,
                    collision.variants.join(", "),
                    collision.value
                ),
            });
        }
    }
}

fn join_lines(lines: &[usize]) -> String {
    lines
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn check_orphans(files: &[PathBuf], findings: &mut Vec<Finding>) -> Result<(), Error> {
    let mut directories: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();

    for file in files {
        if let Some(parent) = file.parent() {
            directories
                .entry(parent.to_path_buf())
                .or_default()
                .push(file.clone());
        }
    }

    for (directory, children) in directories {
        let Some(declarations) = declarations_file(&directory) else {
            continue;
        };

        let names: Vec<String> = children
            .iter()
            .filter_map(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();

        let borrowed: Vec<&str> = names.iter().map(String::as_str).collect();
        let source = read(&declarations)?;
        let declaration_name = declarations
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "mod.rs".to_string());

        for orphan in orphan_modules::analyze(&source, &borrowed) {
            findings.push(Finding {
                check: Check::OrphanModules,
                file: directory.join(&orphan.file),
                line: 1,
                message: format!("`{}` is not declared by `{declaration_name}`", orphan.file),
            });
        }
    }

    Ok(())
}

fn declarations_file(directory: &Path) -> Option<PathBuf> {
    for name in ["mod.rs", "lib.rs", "main.rs"] {
        let candidate = directory.join(name);

        if candidate.is_file() {
            return Some(candidate);
        }
    }

    None
}

/// Renders a report as plain text, one finding per line.
pub fn render_text(report: &Report) -> String {
    let mut output = String::new();

    for finding in &report.findings {
        output.push_str(&format!(
            "{}:{}: {}: {}\n",
            display_path(&finding.file),
            finding.line,
            finding.check.id(),
            finding.message
        ));
    }

    let noun = if report.findings.len() == 1 {
        "finding"
    } else {
        "findings"
    };

    let files = if report.files == 1 { "file" } else { "files" };

    output.push_str(&format!(
        "{} {noun} in {} {files}\n",
        report.findings.len(),
        report.files
    ));

    output
}

/// Renders a report as GitHub Actions workflow commands.
///
/// Each finding becomes an `::error` annotation on the pull request diff. The
/// final line is a plain summary, because an annotation is easy to miss in a
/// collapsed log.
pub fn render_github(report: &Report) -> String {
    let mut output = String::new();

    for finding in &report.findings {
        output.push_str(&format!(
            "::error file={},line={},title={}::{}\n",
            escape_property(&display_path(&finding.file)),
            finding.line,
            finding.check.id(),
            escape_data(&finding.message)
        ));
    }

    let noun = if report.findings.len() == 1 {
        "finding"
    } else {
        "findings"
    };

    output.push_str(&format!(
        "Soroban Merge Guard: {} {noun} in {} files\n",
        report.findings.len(),
        report.files
    ));

    output
}

fn escape_data(value: &str) -> String {
    value
        .replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn escape_property(value: &str) -> String {
    escape_data(value).replace(':', "%3A").replace(',', "%2C")
}

/// Renders a report as JSON with a stable field order.
pub fn render_json(report: &Report) -> String {
    let mut output = String::new();

    output.push_str("{\n");
    output.push_str(&format!("  \"version\": {},\n", quote(VERSION)));
    output.push_str(&format!("  \"files\": {},\n", report.files));
    output.push_str("  \"findings\": [");

    if report.findings.is_empty() {
        output.push_str("],\n");
    } else {
        output.push('\n');

        for (index, finding) in report.findings.iter().enumerate() {
            output.push_str("    {");
            output.push_str(&format!("\"check\": {}, ", quote(finding.check.id())));
            output.push_str(&format!(
                "\"file\": {}, ",
                quote(&display_path(&finding.file))
            ));
            output.push_str(&format!("\"line\": {}, ", finding.line));
            output.push_str(&format!("\"message\": {}", quote(&finding.message)));
            output.push('}');

            if index + 1 < report.findings.len() {
                output.push(',');
            }

            output.push('\n');
        }

        output.push_str("  ],\n");
    }

    output.push_str(&format!(
        "  \"summary\": {{ \"findings\": {} }}\n",
        report.findings.len()
    ));
    output.push_str("}\n");

    output
}

/// Normalises a path for output so that Windows and Unix reports agree.
pub fn display_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn quote(value: &str) -> String {
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');

    for character in value.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            character if (character as u32) < 0x20 => {
                quoted.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => quoted.push(character),
        }
    }

    quoted.push('"');
    quoted
}
