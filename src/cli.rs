//! The command line.
//!
//! Each brush (a command: `paint`, `frame`, `check`, and `brief`) joins the command line in
//! the pull request that makes it work, so the command line never offers a command that
//! does nothing (#1, #29).

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// What `--help` says after the commands, while some brushes are still to come.
const MORE_BRUSHES_TO_COME: &str = "\
More brushes (commands), such as paint, join as they are built. The order is tracked at
https://github.com/vixygrey/gildframe/issues/29.";

/// Write one colour palette into theme files, repository mastheads and banners, and check
/// them against the palette's rules.
#[derive(Debug, Parser)]
#[command(name = "gildframe", version, about, after_help = MORE_BRUSHES_TO_COME)]
#[command(arg_required_else_help = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// The brushes (commands).
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Check SVG art and theme files against a palette: off-palette colours, the art's
    /// rules, and text contrast.
    #[command(after_help = CHECK_HELP)]
    Check(CheckArgs),

    /// Draw a placeholder masthead as SVG: the palette's sky, moon, ground and petals, with
    /// the room's name, room title and tagline. It prints to standard output.
    #[command(after_help = FRAME_HELP)]
    Frame(FrameArgs),
}

const FRAME_HELP: &str = "\
Example: gildframe frame --name Gildframe --room \"the gallery\" \\
           --tagline \"One palette, hung in every room.\" > .assets/gildframe-masthead.svg

The same input always draws the same SVG. Every masthead passes gildframe check against
its palette, or isn't printed.

Exit status: 0 when the SVG is printed, 2 for a usage error, an invalid palette, a palette
missing a role frame needs, text that doesn't fit, or art that would fail check.";

/// `gildframe frame`'s arguments.
#[derive(Debug, Args)]
pub struct FrameArgs {
    /// The room's name, such as Gildframe.
    #[arg(long)]
    pub name: String,

    /// The room, such as "the gallery".
    #[arg(long)]
    pub room: String,

    /// One line about the room.
    #[arg(long)]
    pub tagline: String,

    /// Arrange the petals with this seed, instead of one derived from the name.
    #[arg(long)]
    pub seed: Option<u64>,

    /// Draw with the palette in this KDL file, instead of the built-in Estate palette.
    #[arg(long, value_name = "FILE")]
    pub palette: Option<PathBuf>,
}

const CHECK_HELP: &str = "\
A .svg file is checked as art; any other text file as a theme.

Exit status: 0 when every file passes, 1 when there are findings, 2 for a usage error, a
file that can't be checked, or an invalid palette.";

/// `gildframe check`'s arguments.
#[derive(Debug, Args)]
pub struct CheckArgs {
    /// Check against the palette in this KDL file, instead of the built-in Estate palette.
    #[arg(long, value_name = "FILE")]
    pub palette: Option<PathBuf>,

    /// Print the report as JSON, as docs/check.schema.json describes.
    #[arg(long)]
    pub json: bool,

    /// The files to check.
    #[arg(required = true, value_name = "FILE")]
    pub files: Vec<PathBuf>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    use clap::error::ErrorKind;

    #[test]
    fn the_command_line_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn version_prints_the_crate_version() {
        let error = Cli::try_parse_from(["gildframe", "--version"])
            .expect_err("--version stops parsing to print the version");
        assert_eq!(error.kind(), ErrorKind::DisplayVersion);
        assert_eq!(
            error.to_string(),
            format!("gildframe {}\n", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn help_lists_check_and_says_more_brushes_are_coming() {
        let error = Cli::try_parse_from(["gildframe", "--help"])
            .expect_err("--help stops parsing to print the help");
        assert_eq!(error.kind(), ErrorKind::DisplayHelp);
        let help = error.to_string();
        assert!(help.contains("check"), "{help}");
        assert!(help.contains("More brushes (commands)"), "{help}");
    }

    #[test]
    fn no_arguments_prints_the_help_as_a_usage_error() {
        let error = Cli::try_parse_from(["gildframe"])
            .expect_err("gildframe with no arguments has nothing to do");
        assert_eq!(
            error.kind(),
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn a_brush_still_to_come_is_a_usage_error() {
        let error = Cli::try_parse_from(["gildframe", "paint"]).expect_err("paint isn't built yet");
        assert_eq!(error.kind(), ErrorKind::InvalidSubcommand);
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn frame_needs_name_room_and_tagline() {
        let error = Cli::try_parse_from(["gildframe", "frame", "--name", "A"])
            .expect_err("room and tagline are missing");
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
        let cli = Cli::try_parse_from([
            "gildframe",
            "frame",
            "--name",
            "A",
            "--room",
            "b",
            "--tagline",
            "c",
            "--seed",
            "9",
        ])
        .expect("valid arguments");
        let Command::Frame(args) = cli.command else {
            panic!("expected frame");
        };
        assert_eq!((args.name.as_str(), args.seed), ("A", Some(9)));
    }

    #[test]
    fn check_needs_at_least_one_file() {
        let error = Cli::try_parse_from(["gildframe", "check"]).expect_err("no files");
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn check_takes_a_palette_json_and_files() {
        let cli = Cli::try_parse_from([
            "gildframe",
            "check",
            "--palette",
            "p.kdl",
            "--json",
            "a.svg",
            "b.conf",
        ])
        .expect("valid arguments");
        let Command::Check(args) = cli.command else {
            panic!("expected check");
        };
        assert_eq!(args.palette, Some(PathBuf::from("p.kdl")));
        assert!(args.json);
        assert_eq!(
            args.files,
            [PathBuf::from("a.svg"), PathBuf::from("b.conf")]
        );
    }
}
