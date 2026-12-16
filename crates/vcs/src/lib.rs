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

pub mod error;
pub mod model;

pub use error::{Error, Result};
pub use model::{Hash, Manifest, RevisionId, Trace};
