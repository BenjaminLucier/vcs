//! Core types and storage for `vcs`, a local content-addressable version control system.
//!
//! The model is deliberately small: files are addressed by their [BLAKE3](https://blake3.io)
//! hash, a [`Manifest`] maps normalized relative paths to those hashes, and each revision carries
//! a [`Trace`] describing what changed and why.
//!
//! ```
//! use vcs::{Hash, Manifest};
//!
//! let hash = Hash::of(b"hello\n");
//! let mut manifest = Manifest::new();
//! manifest.insert("hello.txt", hash);
//! assert_eq!(manifest.get("hello.txt"), Some(&hash));
//! ```
//!
//! A [`LocalStore`] keeps objects, manifests and revisions under `.vcs` in a working tree:
//!
//! ```no_run
//! use vcs::{LocalStore, ManifestStore, ObjectStore};
//!
//! let store = LocalStore::init(".")?;
//! let hash = store.put(b"hello\n")?;
//! assert_eq!(store.get(&hash)?, b"hello\n");
//! # Ok::<(), vcs::Error>(())
//! ```

pub mod diff;
pub mod error;
pub mod local;
pub mod model;
pub mod storage;
pub mod worktree;

pub use diff::Change;
pub use error::{Error, Result};
pub use local::{LocalStore, VCS_DIR};
pub use model::{Hash, Manifest, Revision, RevisionId, Trace};
pub use storage::{ManifestStore, ObjectStore, RevisionStore};
pub use worktree::{read_worktree, snapshot_worktree};
