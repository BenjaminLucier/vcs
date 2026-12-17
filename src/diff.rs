//! Manifest diffing.

use std::collections::BTreeSet;

use serde::Serialize;

use crate::model::{Hash, Manifest};

/// How a path changed between two manifests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "change", rename_all = "lowercase")]
pub enum Change {
    /// A path that exists only in the new manifest.
    Added {
        /// The path.
        path: String,
        /// The new content hash.
        hash: Hash,
    },
    /// A path that exists only in the old manifest.
    Removed {
        /// The path.
        path: String,
        /// The removed content hash.
        hash: Hash,
    },
    /// A path whose content hash changed.
    Modified {
        /// The path.
        path: String,
        /// The previous content hash.
        old: Hash,
        /// The new content hash.
        new: Hash,
    },
}

impl Change {
    /// The path that changed.
    #[must_use]
    pub fn path(&self) -> &str {
        match self {
            Self::Added { path, .. } | Self::Removed { path, .. } | Self::Modified { path, .. } => {
                path
            }
        }
    }
}

/// Paths that differ between `old` and `new`, sorted by path.
#[must_use]
pub fn diff(old: &Manifest, new: &Manifest) -> Vec<Change> {
    let mut paths = BTreeSet::new();
    paths.extend(old.0.keys().cloned());
    paths.extend(new.0.keys().cloned());
    let mut changes = Vec::new();
    for path in paths {
        match (old.get(&path), new.get(&path)) {
            (None, Some(hash)) => changes.push(Change::Added { path, hash: *hash }),
            (Some(hash), None) => changes.push(Change::Removed { path, hash: *hash }),
            (Some(old), Some(new)) if old != new => changes.push(Change::Modified {
                path,
                old: *old,
                new: *new,
            }),
            _ => {}
        }
    }
    changes
}
