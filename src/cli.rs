//! The command line.
//!
//! Each brush (a command: `paint`, `frame`, `check`, and `render`) joins the command line in
//! the pull request that makes it work, so the command line never offers a command that
//! does nothing (#1, #29).

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

/// What `--help` says after the commands, while some brushes are still to come.
const MORE_BRUSHES_TO_COME: &str = "\
More paint targets join as they are built. The order is tracked at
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

    /// Render an SVG to PNG with the bundled Liberation fonts, to standard output.
    #[command(after_help = RENDER_HELP)]
    Render(RenderArgs),

    /// Print a target's file for the palette, such as Hallow's palette.json, or check that a
    /// committed one hasn't drifted.
    #[command(after_help = PAINT_HELP)]
    Paint(PaintArgs),
}

const PAINT_HELP: &str = "\
Example: gildframe paint json > theme/palette.json
         gildframe paint json --check theme/palette.json
         gildframe paint css > site/css/estate.css
         gildframe paint kitty > kitty/estate.conf
         gildframe paint noctalia > noctalia/palettes/Estate.json

Keys are colour names, in snake_case for json and starship and as they are for css, unless
the palette's `paint` block for the target renames them. kitty writes the settings its
`paint \"kitty\"` block maps, which must include color0 to color15; noctalia writes every
role and terminal colour of Noctalia's palette, which its `paint \"noctalia\"` block maps.

Exit status: 0 when the file is printed or matches, 1 when --check finds drift, 2 for a
usage error, an invalid palette, two colours with the same key, a kitty block missing any
of color0 to color15, a noctalia block missing a role or terminal colour, or a file --check
can't read.";

/// A paint target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum TargetArg {
    /// `{"name": ..., "colors": {key: "#rrggbb"}}`, as Hallow's theme/palette.json.
    Json,
    /// A stylesheet of one :root block of custom properties, as vixentec-site loads.
    Css,
    /// A colours file of SETTING #rrggbb lines, as Hallow's kitty config includes.
    Kitty,
    /// A [palettes.NAME] table, as Hallow adds to its Starship layout.
    Starship,
    /// A Noctalia palette in format 2, its dark variant, as Hallow's desktop selects.
    Noctalia,
}

/// `gildframe paint`'s arguments.
#[derive(Debug, Args)]
pub struct PaintArgs {
    /// What to paint.
    #[arg(value_enum)]
    pub target: TargetArg,

    /// Check this committed file instead of printing: exit 1, saying what differs, if it
    /// isn't exactly what paint would print.
    #[arg(long, value_name = "FILE")]
    pub check: Option<PathBuf>,

    /// Paint the palette in this KDL file, instead of the built-in Estate palette.
    #[arg(long, value_name = "FILE")]
    pub palette: Option<PathBuf>,
}

const RENDER_HELP: &str = "\
Example: gildframe render --scale 2 .assets/masthead.svg > .assets/masthead.png

Only the bundled faces are used: Liberation Serif (regular and italic) and Liberation Sans
(regular), also as serif and sans-serif. Text they can't set, and SVG with <image>
elements, are refused. PNG is never written to a terminal.

Exit status: 0 when the PNG is printed, 2 for a usage error, a file that can't be read,
SVG that doesn't parse or can't be rendered, or standard output on a terminal.";

/// `gildframe render`'s arguments.
#[derive(Debug, Args)]
pub struct RenderArgs {
    /// Render at this many times the SVG's own size.
    #[arg(long, default_value_t = 1.0, value_parser = positive_scale)]
    pub scale: f32,

    /// The SVG to render.
    #[arg(value_name = "FILE")]
    pub file: PathBuf,
}

/// A `--scale` above 0 and at most 16.
fn positive_scale(text: &str) -> Result<f32, String> {
    let scale: f32 = text
        .parse()
        .map_err(|_| format!("`{text}` isn't a number"))?;
    if scale > 0.0 && scale <= 16.0 {
        Ok(scale)
    } else {
        Err(format!(
            "the scale must be above 0 and at most 16, not {scale}"
        ))
    }
}

/// Which piece of art `frame` draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SizeArg {
    /// The README masthead, 1200 by 300 (PNG at 2400 by 600).
    Masthead,
    /// The social preview, 1280 by 640.
    Social,
}

/// A room's motif, named for the room's repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum MotifArg {
    /// vixygrey, the front gate: a gothic manor against a full moon, a blossoming branch.
    Vixygrey,
    /// Wychhollow, the manor: a gabled manor with two spired towers under a full moon.
    Wychhollow,
    /// Briarcrypt, the strongroom: a briar-wrapped iron door with a glowing keyhole.
    Briarcrypt,
    /// Hexward, the scrying room: a unicursal hexagram in a hexagon, a crescent at its heart.
    HexwardMcp,
    /// Malefica, the inquest: scales before a full moon, weighing a petal against a gem.
    MaleficaMcp,
    /// Hallow, the threshold: candles on a doorstep under a crescent moon.
    Hallow,
    /// vixentec-site, the parlour: a full moon behind a blossoming branch.
    VixentecSite,
    /// Hedgewitch, the grounds: a briar hedge, shears resting on it, a crescent moon.
    Hedgewitch,
    /// Wyrdleaf, the library: an open book rooted in the ground, a thread linking two pages.
    Wyrdleaf,
    /// Quickening, the nursery: a seedling in a pot on a windowsill, a crescent moon, a petal.
    Quickening,
    /// Gildframe, the gallery: an ornate empty portrait frame, a petal caught on its edge.
    Gildframe,
    /// Muniment, the muniment room: a charter hanging from a rod, a Leaf wax seal at its foot.
    Muniment,
}

const FRAME_HELP: &str = "\
Example: gildframe frame --name Gildframe --room \"the gallery\" \\
           --tagline \"One palette, hung in every room.\" > .assets/gildframe-masthead.svg

The same input always draws the same SVG. Every masthead passes gildframe check against
its palette, or isn't printed.

--motif NAME draws the room's motif on the right, in place of the moon; without it, frame
draws a placeholder that borrows no room's motif.

--size social draws the social preview; --png prints PNG at the master guide's sizes
(2400 by 600, and 1280 by 640) with the bundled fonts, and never to a terminal.

Exit status: 0 when the art is printed, 2 for a usage error, an invalid palette, a palette
missing a role frame needs, text that doesn't fit, art that would fail check, or PNG asked
for with standard output on a terminal.";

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

    /// Which piece of art to draw.
    #[arg(long, value_enum, default_value_t = SizeArg::Masthead)]
    pub size: SizeArg,

    /// Print PNG instead of SVG (never to a terminal).
    #[arg(long)]
    pub png: bool,

    /// Draw this room's motif, named for its repository, instead of the placeholder's moon.
    #[arg(long, value_enum, value_name = "NAME")]
    pub motif: Option<MotifArg>,

    /// Draw with the palette in this KDL file, instead of the built-in Estate palette.
    #[arg(long, value_name = "FILE")]
    pub palette: Option<PathBuf>,
}

const CHECK_HELP: &str = "\
A .svg file is checked as art; a .png, .jpg or .jpeg file as raster art, for colour only;
any other text file as a theme.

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
    fn help_lists_check_and_says_more_targets_are_coming() {
        let error = Cli::try_parse_from(["gildframe", "--help"])
            .expect_err("--help stops parsing to print the help");
        assert_eq!(error.kind(), ErrorKind::DisplayHelp);
        let help = error.to_string();
        assert!(help.contains("check"), "{help}");
        assert!(help.contains("More paint targets"), "{help}");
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
    fn an_unknown_brush_is_a_usage_error() {
        let error = Cli::try_parse_from(["gildframe", "sketch"]).expect_err("no such brush");
        assert_eq!(error.kind(), ErrorKind::InvalidSubcommand);
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn paint_takes_a_target_and_a_check() {
        let cli = Cli::try_parse_from(["gildframe", "paint", "json", "--check", "p.json"])
            .expect("valid arguments");
        let Command::Paint(args) = cli.command else {
            panic!("expected paint");
        };
        assert_eq!(args.target, TargetArg::Json);
        assert_eq!(args.check, Some(PathBuf::from("p.json")));
        let error = Cli::try_parse_from(["gildframe", "paint", "toml"]).expect_err("no target");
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
        assert_eq!((args.size, args.png), (SizeArg::Masthead, false));
    }

    #[test]
    fn frame_takes_a_size_and_png() {
        let cli = Cli::try_parse_from([
            "gildframe",
            "frame",
            "--name",
            "A",
            "--room",
            "b",
            "--tagline",
            "c",
            "--size",
            "social",
            "--png",
        ])
        .expect("valid arguments");
        let Command::Frame(args) = cli.command else {
            panic!("expected frame");
        };
        assert_eq!((args.size, args.png), (SizeArg::Social, true));
    }

    #[test]
    fn frame_takes_a_known_motif_and_refuses_others() {
        let text = ["--name", "A", "--room", "b", "--tagline", "c"];
        let cli = Cli::try_parse_from(
            ["gildframe", "frame", "--motif", "gildframe"]
                .into_iter()
                .chain(text),
        )
        .expect("valid arguments");
        let Command::Frame(args) = cli.command else {
            panic!("expected frame");
        };
        assert_eq!(args.motif, Some(MotifArg::Gildframe));
        let error = Cli::try_parse_from(
            ["gildframe", "frame", "--motif", "nowhere"]
                .into_iter()
                .chain(text),
        )
        .expect_err("no such motif");
        assert_eq!(error.kind(), ErrorKind::InvalidValue);
        assert_eq!(error.exit_code(), 2);
        assert!(error.to_string().contains("gildframe"), "{error}");
    }

    #[test]
    fn render_takes_a_file_and_a_sane_scale() {
        let cli = Cli::try_parse_from(["gildframe", "render", "--scale", "2", "a.svg"])
            .expect("valid arguments");
        let Command::Render(args) = cli.command else {
            panic!("expected render");
        };
        assert_eq!((args.scale, args.file), (2.0, PathBuf::from("a.svg")));
        for bad in ["0", "-1", "17", "x"] {
            let error = Cli::try_parse_from(["gildframe", "render", "--scale", bad, "a.svg"])
                .expect_err("a bad scale");
            assert_eq!(error.exit_code(), 2, "{bad}");
        }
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
