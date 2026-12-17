//! Reading a working tree into a manifest.

use std::path::{Component, Path};

use ignore::WalkBuilder;

use crate::error::{Error, Result};
use crate::model::{Hash, Manifest};
use crate::storage::ObjectStore;

/// Read the manifest of the working tree under `root`, storing each file's bytes in `store`.
///
/// `.vcs` and `.git` are skipped. `.gitignore`, `.git/info/exclude` and `.vcsignore` rules are
/// honored, and paths are normalized to relative UNIX paths.
///
/// # Errors
/// Returns an error if the tree cannot be walked, a file cannot be read, or an object cannot be
/// stored.
pub fn snapshot_worktree(root: &Path, store: &impl ObjectStore) -> Result<Manifest> {
    read_manifest_with(root, |bytes| store.put(bytes))
}

/// Read the manifest of the working tree under `root` without writing to any store.
///
/// `.vcs` and `.git` are skipped. `.gitignore`, `.git/info/exclude` and `.vcsignore` rules are
/// honored, and paths are normalized to relative UNIX paths.
///
/// # Errors
/// Returns an error if the tree cannot be walked or a file cannot be read.
pub fn read_worktree(root: &Path) -> Result<Manifest> {
    read_manifest_with(root, |bytes| Ok(Hash::of(bytes)))
}

fn read_manifest_with(
    root: &Path,
    mut hash: impl FnMut(&[u8]) -> Result<Hash>,
) -> Result<Manifest> {
    let mut manifest = Manifest::new();
    let walker = WalkBuilder::new(root)
        .hidden(false)
        .require_git(false)
        .parents(true)
        .git_ignore(true)
        .git_global(false)
        .git_exclude(true)
        .add_custom_ignore_filename(".vcsignore")
        .filter_entry(|entry| !is_internal(entry.file_name()))
        .build();
    for entry in walker {
        let entry = entry.map_err(|error| Error::Io(std::io::Error::other(error.to_string())))?;
        if !entry
            .file_type()
            .is_some_and(|file_type| file_type.is_file())
        {
            continue;
        }
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .map_err(|error| Error::Io(std::io::Error::other(error.to_string())))?;
        let bytes = std::fs::read(path)?;
        manifest.insert(normalize_path(relative), hash(&bytes)?);
    }
    Ok(manifest)
}

fn is_internal(name: &std::ffi::OsStr) -> bool {
    name == ".vcs" || name == ".git"
}

fn normalize_path(path: &Path) -> String {
    path.components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}
