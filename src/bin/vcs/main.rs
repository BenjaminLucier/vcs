//! The `vcs` command: a local content-addressable version control system.

mod cli;
mod commands;
mod theme;

use std::io::Write;
use std::process::ExitCode;

use clap::Parser;

use crate::cli::Args;

fn main() -> ExitCode {
    match commands::run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let mut stderr = anstream::stderr();
            let _ = writeln!(stderr, "{} {error:#}", theme::paint(theme::BAD, "error:"));
            ExitCode::FAILURE
        }
    }
}
