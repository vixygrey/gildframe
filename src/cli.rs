//! The command line.
//!
//! Each brush (a command: `paint`, `frame`, `check`, and `brief`) joins the command line in
//! the pull request that makes it work, so the command line never offers a command that
//! does nothing (#1, #29).

use clap::Parser;

/// What `--help` says after the options, while no brush is available.
const NO_BRUSHES_YET: &str = "\
No brushes (commands) are available yet: paint, frame and check each join as they are
built. The order is tracked at https://github.com/vixygrey/gildframe/issues/29.";

/// Write one colour palette into theme files, repository mastheads and banners, and check
/// them against the palette's rules.
#[derive(Debug, Parser)]
#[command(name = "gildframe", version, about, after_help = NO_BRUSHES_YET)]
#[command(arg_required_else_help = true)]
pub struct Cli {}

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
    fn help_says_no_brush_is_available_yet() {
        let error = Cli::try_parse_from(["gildframe", "--help"])
            .expect_err("--help stops parsing to print the help");
        assert_eq!(error.kind(), ErrorKind::DisplayHelp);
        assert!(
            error
                .to_string()
                .contains("No brushes (commands) are available yet")
        );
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
    fn an_unknown_argument_is_a_usage_error() {
        let error = Cli::try_parse_from(["gildframe", "paint"])
            .expect_err("no brush is available yet, so paint is unknown");
        assert_eq!(error.kind(), ErrorKind::UnknownArgument);
        assert_eq!(error.exit_code(), 2);
    }
}
