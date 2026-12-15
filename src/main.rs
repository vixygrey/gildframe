//! The `gildframe` binary: parses the command line and reports the result.
//!
//! Exit statuses: 0 when the command did what was asked, and 2 for a usage error, such as
//! an unknown option or no arguments at all, which clap reports with the help. Each brush
//! documents any other status it uses as it joins.

use clap::Parser;
use gildframe::cli::Cli;

fn main() {
    // Parsing prints the help, the version or a usage error itself, and exits with the
    // statuses above.
    let Cli {} = Cli::parse();
}
