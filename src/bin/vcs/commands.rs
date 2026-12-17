//! What each command does.

use std::io::{ErrorKind, Write};
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;
use vcs::{
    Change, Hash, LocalStore, Manifest, ManifestStore, Revision, RevisionStore, Trace,
    read_worktree, snapshot_worktree,
};

use crate::cli::{Args, Command};
use crate::theme;

/// How many hex digits of a revision hash the human output shows.
const SHORT_HASH: usize = 12;

/// A revision as `--json` prints it: its hash beside its stored fields.
#[derive(Serialize)]
struct Entry<'a> {
    hash: Hash,
    #[serde(flatten)]
    revision: &'a Revision,
}

/// The first [`SHORT_HASH`] hex digits of `hash`.
fn short(hash: &Hash) -> String {
    hash.to_hex()[..SHORT_HASH].to_owned()
}

/// Run the parsed command.
pub(crate) fn run(args: Args) -> Result<()> {
    match args.command {
        None => write_output(&format!(
            "{}\n",
            theme::paint(theme::ACCENT, "Version control for the agent era.")
        )),
        Some(Command::Init { path }) => init(&path),
        Some(Command::Commit {
            message,
            intent,
            json,
        }) => commit(&message, intent.as_deref(), json),
        Some(Command::Status { json }) => status(json),
        Some(Command::Log { json }) => log(json),
    }
}

fn init(path: &Path) -> Result<()> {
    let store =
        LocalStore::init(path).with_context(|| format!("initializing {}", path.display()))?;
    let root = store
        .root()
        .canonicalize()
        .with_context(|| format!("resolving {}", store.root().display()))?;
    write_output(&format!(
        "{} Initialized empty vcs repository in {}\n",
        theme::paint(theme::GOOD, "✓"),
        theme::paint(theme::INFO, root.join(".vcs").display())
    ))
}

fn commit(message: &str, intent: Option<&str>, json: bool) -> Result<()> {
    let cwd = std::env::current_dir().context("reading the current directory")?;
    let store = LocalStore::discover(&cwd)?;
    let manifest = snapshot_worktree(store.root(), &store)?;
    let manifest_hash = store.put_manifest(&manifest)?;
    let trace = Trace {
        summary: message.to_owned(),
        intent: intent.map(str::to_owned),
        verification: None,
        extra: serde_json::Value::Null,
    };
    let revision = Revision::new(store.head()?, manifest_hash, trace);
    let hash = store.put_revision(&revision)?;
    store.set_head(&hash)?;
    if json {
        let entry = Entry {
            hash,
            revision: &revision,
        };
        return write_output(&format!("{}\n", serde_json::to_string_pretty(&entry)?));
    }
    let files = if manifest.len() == 1 {
        "1 file".to_owned()
    } else {
        format!("{} files", manifest.len())
    };
    write_output(&format!(
        "{} {} {} {} {}\n",
        theme::paint(theme::GOOD, "✓"),
        theme::paint(theme::INFO, &revision.change_id),
        theme::paint(theme::MUTED, short(&hash)),
        revision.trace.summary,
        theme::paint(theme::MUTED, &files)
    ))
}

fn status(json: bool) -> Result<()> {
    let cwd = std::env::current_dir().context("reading the current directory")?;
    let store = LocalStore::discover(&cwd)?;
    let previous = match store.head()? {
        Some(hash) => {
            let revision = store.get_revision(&hash)?;
            store.get_manifest(&revision.manifest)?
        }
        None => Manifest::new(),
    };
    let current = read_worktree(store.root())?;
    let changes = vcs::diff::diff(&previous, &current);
    if json {
        return write_output(&format!("{}\n", serde_json::to_string_pretty(&changes)?));
    }
    if changes.is_empty() {
        return write_output(&format!("{} clean\n", theme::paint(theme::GOOD, "✓")));
    }
    let lines = changes
        .iter()
        .map(|change| match change {
            Change::Added { path, .. } => format!("{} {path}", theme::paint(theme::GOOD, "A")),
            Change::Modified { path, .. } => format!("{} {path}", theme::paint(theme::WARN, "M")),
            Change::Removed { path, .. } => format!("{} {path}", theme::paint(theme::BAD, "D")),
        })
        .collect::<Vec<_>>();
    write_output(&format!("{}\n", lines.join("\n")))
}

fn log(json: bool) -> Result<()> {
    let cwd = std::env::current_dir().context("reading the current directory")?;
    let store = LocalStore::discover(&cwd)?;
    let mut revisions = Vec::new();
    let mut next = store.head()?;
    while let Some(hash) = next {
        let revision = store.get_revision(&hash)?;
        next = revision.parent;
        revisions.push((hash, revision));
    }
    if json {
        let entries = revisions
            .iter()
            .map(|(hash, revision)| Entry {
                hash: *hash,
                revision,
            })
            .collect::<Vec<_>>();
        return write_output(&format!("{}\n", serde_json::to_string_pretty(&entries)?));
    }
    if revisions.is_empty() {
        return write_output(&format!(
            "{}\n",
            theme::paint(theme::MUTED, "no revisions yet")
        ));
    }
    let lines = revisions
        .iter()
        .map(|(hash, revision)| {
            format!(
                "{} {} {}",
                theme::paint(theme::INFO, &revision.change_id),
                theme::paint(theme::MUTED, short(hash)),
                revision.trace.summary
            )
        })
        .collect::<Vec<_>>();
    write_output(&format!("{}\n", lines.join("\n")))
}

fn write_output(text: &str) -> Result<()> {
    let mut stdout = anstream::stdout();
    let result = stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush());
    match result {
        Ok(()) => Ok(()),
        // A closed pipe (`vcs log | head`) is not a failure.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(error).context("writing to standard output"),
    }
}
