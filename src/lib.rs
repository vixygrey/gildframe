//! Gildframe reads a colour palette and its usage rules from one KDL file, and paints
//! them into theme files, repository mastheads and banners, and checks existing work
//! against them.
//!
//! The library holds everything the `gildframe` binary does, so the brushes and their
//! tests use it directly; the binary only parses the command line and reports the result.

pub mod brief;
pub mod check;
pub mod cli;
pub mod frame;
pub mod paint;
pub mod palette;
pub mod render;
