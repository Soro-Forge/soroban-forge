//! Command line entry point for Soroban Merge Guard.

use std::path::PathBuf;
use std::process::ExitCode;

use forge_cli::{render_github, render_json, render_text, Check, Options, VERSION};

const USAGE: &str = "\
Run the Soroban Merge Guard checks over a Rust source tree.

Usage:
  forge [OPTIONS] [PATH]...

Arguments:
  PATH                 File or directory to check. Defaults to the current directory.

Options:
  --check <NAME>       Run only this check. Repeatable. Use `all` for every check.
  --format <FORMAT>    text (default), json, or github for workflow annotations.
  --ignore <NAME>      Skip a directory name. Repeatable.
  --list-checks        Print the available checks and exit.
  -h, --help           Print this help and exit.
  -V, --version        Print the version and exit.

Exit codes:
  0  no findings
  1  findings
  2  usage error or unreadable path
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Text,
    Json,
    Github,
}

#[derive(Debug)]
struct Args {
    paths: Vec<PathBuf>,
    options: Options,
    format: Format,
}

enum Parsed {
    Run(Args),
    Help,
    Version,
    ListChecks,
}

fn main() -> ExitCode {
    match parse(std::env::args().skip(1).collect()) {
        Ok(Parsed::Help) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Parsed::Version) => {
            println!("forge {VERSION}");
            ExitCode::SUCCESS
        }
        Ok(Parsed::ListChecks) => {
            list_checks();
            ExitCode::SUCCESS
        }
        Ok(Parsed::Run(args)) => execute(args),
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!();
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn execute(args: Args) -> ExitCode {
    let paths = if args.paths.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        args.paths
    };

    match forge_cli::run(&paths, &args.options) {
        Ok(report) => {
            match args.format {
                Format::Text => print!("{}", render_text(&report)),
                Format::Json => print!("{}", render_json(&report)),
                Format::Github => print!("{}", render_github(&report)),
            }

            if report.is_clean() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

fn list_checks() {
    for check in Check::ALL {
        println!("{:<20} {}", check.id(), check.description());
    }
}

fn parse(values: Vec<String>) -> Result<Parsed, String> {
    let mut paths = Vec::new();
    let mut options = Options::default();
    let mut format = Format::Text;
    let mut index = 0usize;
    let mut positional_only = false;

    while index < values.len() {
        let value = &values[index];

        if positional_only {
            paths.push(PathBuf::from(value));
            index += 1;
            continue;
        }

        match value.as_str() {
            "--" => {
                positional_only = true;
                index += 1;
            }
            "-h" | "--help" => return Ok(Parsed::Help),
            "-V" | "--version" => return Ok(Parsed::Version),
            "--list-checks" => return Ok(Parsed::ListChecks),
            "--check" => {
                let name = next(&values, &mut index, "--check")?;

                if name == "all" {
                    options.checks.clear();
                } else {
                    let check = Check::parse(&name).ok_or_else(|| {
                        format!("unknown check `{name}`. Run `forge --list-checks`.")
                    })?;

                    if !options.checks.contains(&check) {
                        options.checks.push(check);
                    }
                }
            }
            "--format" => {
                let value = next(&values, &mut index, "--format")?;

                format = match value.as_str() {
                    "text" => Format::Text,
                    "json" => Format::Json,
                    "github" => Format::Github,
                    other => {
                        return Err(format!(
                            "unknown format `{other}`. Expected `text`, `json` or `github`."
                        ))
                    }
                };
            }
            "--ignore" => {
                let name = next(&values, &mut index, "--ignore")?;
                options.ignore.push(name);
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown option `{other}`"));
            }
            other => paths.push(PathBuf::from(other)),
        }

        index += 1;
    }

    Ok(Parsed::Run(Args {
        paths,
        options,
        format,
    }))
}

fn next(values: &[String], index: &mut usize, option: &str) -> Result<String, String> {
    *index += 1;

    values
        .get(*index)
        .cloned()
        .ok_or_else(|| format!("{option} needs a value"))
}
