//! Errors returned by the `vcs` crate.

use std::path::PathBuf;

use crate::model::Hash;

/// The error type for the `vcs` crate.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A hash string was not a valid 64-character hexadecimal BLAKE3 digest.
    #[error("invalid hash: {0}")]
    InvalidHash(String),
    /// A change id was not a valid ULID.
    #[error("invalid change id: {0}")]
    InvalidChangeId(String),
    /// A content object was not found in the store.
    #[error("object not found: {0}")]
    ObjectNotFound(Hash),
    /// A stored object's bytes do not hash to its address: the store was altered or damaged.
    #[error("object {0} is corrupt: its content does not match its hash")]
    CorruptObject(Hash),
    /// A revision was not found in the store.
    #[error("revision not found: {0}")]
    RevisionNotFound(Hash),
    /// No `.vcs` directory was found at or above the given path.
    #[error("not a vcs repository at or above {}", .0.display())]
    NotARepository(PathBuf),
    /// A file could not be read or written.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A JSON document could not be encoded or decoded.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// A result whose error type is [`Error`].
pub type Result<T> = std::result::Result<T, Error>;
