//! Command line entry point for the luisfontecilla.cl static site generator.

mod builder;
mod content;
mod renderer;
mod seo;

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "Usage: site [--help] [--root <DIR>] [--output <DIR>]";
const HELP: &str = "Usage: site [--help] [--root <DIR>] [--output <DIR>]\n\nBuilds the portfolio site from <root> into <root>/dist (or --output).\n";

#[derive(Debug)]
enum Command {
    Help,
    Build {
        root: PathBuf,
        output: Option<PathBuf>,
    },
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<Command, String> {
    let mut root = PathBuf::from(".");
    let mut output = None;
    let mut args = args.into_iter();
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--root" => {
                let value = args.next().ok_or("missing value for `--root`")?;
                root = PathBuf::from(value);
            }
            "--output" => {
                let value = args.next().ok_or("missing value for `--output`")?;
                output = Some(PathBuf::from(value));
            }
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    Ok(Command::Build { root, output })
}

fn main() -> ExitCode {
    let command = match parse_args(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("site: error: {message}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    let (root, output) = match command {
        Command::Help => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Command::Build { root, output } => {
            let output = output.unwrap_or_else(|| root.join("dist"));
            (root, output)
        }
    };

    match builder::build(&root, &output) {
        Ok(()) => {
            println!("site: generated {}", output.display());
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("site: error: {message}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(arguments: &[&str]) -> Result<Command, String> {
        parse_args(arguments.iter().map(|argument| argument.to_string()))
    }

    #[test]
    fn defaults_to_current_directory_and_derived_output() {
        match parse(&[]).expect("defaults parse") {
            Command::Build { root, output } => {
                assert_eq!(root, PathBuf::from("."));
                assert_eq!(output, None);
            }
            Command::Help => panic!("expected a build command"),
        }
    }

    #[test]
    fn parses_explicit_root_and_output() {
        match parse(&["--root", "site", "--output", "out"]).expect("explicit paths parse") {
            Command::Build { root, output } => {
                assert_eq!(root, PathBuf::from("site"));
                assert_eq!(output, Some(PathBuf::from("out")));
            }
            Command::Help => panic!("expected a build command"),
        }
    }

    #[test]
    fn rejects_unknown_arguments_and_missing_values() {
        assert_eq!(
            parse(&["--bogus"]).unwrap_err(),
            "unknown argument `--bogus`"
        );
        assert_eq!(
            parse(&["--root"]).unwrap_err(),
            "missing value for `--root`"
        );
        assert_eq!(
            parse(&["--output"]).unwrap_err(),
            "missing value for `--output`"
        );
        assert_eq!(parse(&["extra"]).unwrap_err(), "unknown argument `extra`");
    }
}
