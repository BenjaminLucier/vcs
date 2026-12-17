//! Command-line arguments.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::theme;

/// A local content-addressable version control system.
#[derive(Parser)]
#[command(name = "vcs", version, about, styles = theme::clap_styles())]
pub(crate) struct Args {
    /// The command to run.
    #[command(subcommand)]
    pub(crate) command: Option<Command>,
}

/// The commands `vcs` understands.
#[derive(Subcommand)]
pub(crate) enum Command {
    /// Create an empty repository.
    Init {
        /// Directory to initialize; defaults to the current directory.
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Snapshot the working tree into a new revision.
    Commit {
        /// Plain-English summary of the change.
        #[arg(short, long)]
        message: String,
        /// Prompt, task id, or trigger that produced the change.
        #[arg(long)]
        intent: Option<String>,
        /// Print the new revision as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Show the working tree's changes since the current revision.
    Status {
        /// Print the changes as JSON.
        #[arg(long)]
        json: bool,
    },
    /// List revisions from the current one back to the first.
    Log {
        /// Print the revisions as JSON.
        #[arg(long)]
        json: bool,
    },
}
