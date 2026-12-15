//! The `gildframe` binary: parses the command line, runs the brush, and reports the result.
//!
//! Exit statuses: 0 when the command did what was asked, and 2 for a usage error, such as
//! an unknown option or no arguments at all, which clap reports with the help. `check`
//! also uses 1 for findings, and 2 for a file it can't check or an invalid palette;
//! `frame` uses 2 for an invalid palette, a missing role, or text that doesn't fit.

use std::process::ExitCode;

use clap::Parser;
use gildframe::check;
use gildframe::cli::{CheckArgs, Cli, Command, FrameArgs};
use gildframe::frame::{self, Masthead};
use gildframe::palette::Palette;

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Check(args) => run_check(&args),
        Command::Frame(args) => run_frame(&args),
    }
}

/// The built-in Estate palette, or the one `path` names; an invalid palette is printed and
/// becomes exit status 2.
fn palette(path: Option<&std::path::Path>) -> Result<Palette, ExitCode> {
    match path {
        None => Ok(Palette::estate()),
        Some(path) => Palette::load(path).map_err(|error| {
            eprintln!("{error}");
            ExitCode::from(2)
        }),
    }
}

fn run_frame(args: &FrameArgs) -> ExitCode {
    let palette = match palette(args.palette.as_deref()) {
        Ok(palette) => palette,
        Err(status) => return status,
    };
    let text = Masthead {
        name: &args.name,
        room: &args.room,
        tagline: &args.tagline,
        seed: args.seed,
    };
    match frame::masthead(&palette, &text) {
        Ok(svg) => {
            print!("{svg}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("frame: {error}");
            ExitCode::from(2)
        }
    }
}

fn run_check(args: &CheckArgs) -> ExitCode {
    let palette = match palette(args.palette.as_deref()) {
        Ok(palette) => palette,
        Err(status) => return status,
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
