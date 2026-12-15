//! The `gildframe` binary: parses the command line, runs the brush, and reports the result.
//!
//! Exit statuses: 0 when the command did what was asked, and 2 for a usage error, such as
//! an unknown option or no arguments at all, which clap reports with the help. `check`
//! also uses 1 for findings, and 2 for a file it can't check or an invalid palette.

use std::process::ExitCode;

use clap::Parser;
use gildframe::check;
use gildframe::cli::{CheckArgs, Cli, Command};
use gildframe::palette::Palette;

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Check(args) => run_check(&args),
    }
}

fn run_check(args: &CheckArgs) -> ExitCode {
    let palette = match &args.palette {
        None => Palette::estate(),
        Some(path) => match Palette::load(path) {
            Ok(palette) => palette,
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::from(2);
            }
        },
    };
    let report = check::check(&palette, &args.files);
    if args.json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.findings_text());
        eprint!("{}", report.summary_text());
    }
    ExitCode::from(report.exit_status())
}
