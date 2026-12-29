//! The `gildframe` binary: parses the command line, runs the brush, and reports the result.
//!
//! Exit statuses: 0 when the command did what was asked, and 2 for a usage error, such as
//! an unknown option or no arguments at all, which clap reports with the help. `check`
//! also uses 1 for findings, and 2 for a file it can't check or an invalid palette;
//! `frame` uses 2 for an invalid palette, a missing role, text that doesn't fit, or art
//! that would fail `check`; `frame --png` and `render` also use 2 for standard output on a
//! terminal, and `render` for SVG it can't read or render; `paint` uses 1 when `--check` finds drift, and 2 for colours with the same key or a file it can't read.

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use clap::Parser;
use gildframe::check;
use gildframe::cli::{
    CheckArgs, Cli, Command, FrameArgs, MotifArg, PaintArgs, RenderArgs, SizeArg, TargetArg,
};
use gildframe::frame::{self, Masthead, Motif, Size};
use gildframe::paint::{self, Target};
use gildframe::palette::Palette;
use gildframe::render;

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Check(args) => run_check(&args),
        Command::Frame(args) => run_frame(&args),
        Command::Render(args) => run_render(&args),
        Command::Paint(args) => run_paint(&args),
    }
}

fn run_paint(args: &PaintArgs) -> ExitCode {
    let palette = match palette(args.palette.as_deref()) {
        Ok(palette) => palette,
        Err(status) => return status,
    };
    let target = match args.target {
        TargetArg::Json => Target::Json,
        TargetArg::Css => Target::Css,
        TargetArg::Kitty => Target::Kitty,
        TargetArg::Starship => Target::Starship,
        TargetArg::Noctalia => Target::Noctalia,
    };
    let Some(path) = &args.check else {
        return match paint::paint(&palette, target) {
            Ok(file) => print_bytes(file.as_bytes()),
            Err(error) => {
                eprintln!("paint: {error}");
                ExitCode::from(2)
            }
        };
    };
    let committed = match read_text(path, "the file to check") {
        Ok(text) => text,
        Err(status) => return status,
    };
    match paint::check(&palette, target, &committed) {
        Ok(None) => {
            eprintln!(
                "{}: matches the `{}` palette's {} target",
                path.display(),
                palette.name(),
                target.name()
            );
            ExitCode::SUCCESS
        }
        Ok(Some(drift)) => {
            eprintln!(
                "{}: has drifted from the `{}` palette: {drift}\n  regenerate it with `gildframe paint {} > {}`",
                path.display(),
                palette.name(),
                target.name(),
                path.display()
            );
            ExitCode::from(1)
        }
        Err(error) => {
            eprintln!("paint: {error}");
            ExitCode::from(2)
        }
    }
}

fn size(arg: SizeArg) -> Size {
    match arg {
        SizeArg::Masthead => Size::Masthead,
        SizeArg::Social => Size::Social,
    }
}

/// A text file, or the error printed and exit status 2.
fn read_text(path: &std::path::Path, what: &str) -> Result<String, ExitCode> {
    std::fs::read_to_string(path).map_err(|error| {
        eprintln!(
            "{}: can't read {what}: {error}\n  check the path, and that it is a readable text file",
            path.display()
        );
        ExitCode::from(2)
    })
}

/// Refuses to write PNG to a terminal (the render decision).
fn png_allowed() -> Result<(), ExitCode> {
    if std::io::stdout().is_terminal() {
        eprintln!(
            "won't print PNG to a terminal\n  redirect it to a file, for example `> masthead.png`"
        );
        Err(ExitCode::from(2))
    } else {
        Ok(())
    }
}

/// Writes bytes to standard output; a failed write (such as a closed pipe) is reported.
fn print_bytes(bytes: &[u8]) -> ExitCode {
    let mut out = std::io::stdout().lock();
    match out.write_all(bytes).and_then(|()| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("couldn't write the output: {error}");
            ExitCode::from(2)
        }
    }
}

fn run_render(args: &RenderArgs) -> ExitCode {
    if let Err(status) = png_allowed() {
        return status;
    }
    let svg = match std::fs::read_to_string(&args.file) {
        Ok(svg) => svg,
        Err(error) => {
            eprintln!(
                "{}: can't read it: {error}\n  check the path, and that it is a readable SVG file",
                args.file.display()
            );
            return ExitCode::from(2);
        }
    };
    match render::png(&svg, args.scale) {
        Ok(png) => print_bytes(&png),
        Err(error) => {
            eprintln!("{}: {error}", args.file.display());
            ExitCode::from(2)
        }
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
        size: size(args.size),
        motif: args.motif.map(|motif| match motif {
            MotifArg::Vixygrey => Motif::Vixygrey,
            MotifArg::Wychhollow => Motif::Wychhollow,
            MotifArg::Briarcrypt => Motif::Briarcrypt,
            MotifArg::HexwardMcp => Motif::HexwardMcp,
            MotifArg::MaleficaMcp => Motif::MaleficaMcp,
            MotifArg::Hallow => Motif::Hallow,
            MotifArg::VixentecSite => Motif::VixentecSite,
            MotifArg::Hedgewitch => Motif::Hedgewitch,
            MotifArg::Wyrdleaf => Motif::Wyrdleaf,
            MotifArg::Quickening => Motif::Quickening,
            MotifArg::Gildframe => Motif::Gildframe,
            MotifArg::Muniment => Motif::Muniment,
        }),
    };
    if args.png {
        if let Err(status) = png_allowed() {
            return status;
        }
        return match frame::png(&palette, &text) {
            Ok(png) => print_bytes(&png),
            Err(error) => {
                eprintln!("frame: {error}");
                ExitCode::from(2)
            }
        };
    }
    match frame::masthead(&palette, &text) {
        Ok(svg) => print_bytes(svg.as_bytes()),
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
