//! What each command does.

use std::io::{ErrorKind, Write};

use anyhow::{Context, Result};

use crate::cli::Args;
use crate::theme;

/// Run the parsed command.
pub(crate) fn run(_args: Args) -> Result<()> {
    write_line(&theme::paint(
        theme::ACCENT,
        "Version control for the agent era.",
    ))
}

/// Write one result line to standard output.
fn write_line(line: &str) -> Result<()> {
    let mut stdout = anstream::stdout();
    match writeln!(stdout, "{line}") {
        Ok(()) => {
            let _ = stdout.flush();
            Ok(())
        }
        // A closed pipe (`vcs | head`) is not a failure.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(error).context("writing to standard output"),
    }
}
