//! Command-line arguments.

use clap::Parser;

use crate::theme;

/// A local content-addressable version control system.
#[derive(Parser)]
#[command(name = "vcs", version, about, styles = theme::clap_styles())]
pub(crate) struct Args {}
