//! The core data model: content hashes, change ids, manifests, revisions and traces.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::Error;

/// A BLAKE3 content hash, serialized as lowercase hexadecimal.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hash([u8; 32]);

impl Hash {
    /// Hash `bytes` with BLAKE3.
    #[must_use]
    pub fn of(bytes: impl AsRef<[u8]>) -> Self {
        Self(*blake3::hash(bytes.as_ref()).as_bytes())
    }

    /// The raw 32-byte digest.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The lowercase hexadecimal form.
    #[must_use]
    pub fn to_hex(&self) -> String {
        blake3::Hash::from_bytes(self.0).to_hex().to_string()
    }
}

impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl FromStr for Hash {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        blake3::Hash::from_hex(s)
            .map(|hash| Self(*hash.as_bytes()))
            .map_err(|_| Error::InvalidHash(s.to_owned()))
    }
}

impl Serialize for Hash {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Hash {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let hex = String::deserialize(deserializer)?;
        hex.parse().map_err(serde::de::Error::custom)
    }
}

/// A change identifier: a ULID string, sortable by creation time.
///
/// A change keeps its id when it is rewritten (amended, rebased), while each rewrite is a new
/// [`Revision`] with a new hash. Follow a piece of work by its change id; pin exact content by
/// its revision hash.
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChangeId(String);

impl ChangeId {
    /// Generate a new change id from the current time and randomness.
    #[must_use]
    pub fn new() -> Self {
        Self(ulid::Ulid::generate().to_string())
    }

    /// The identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for ChangeId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ChangeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for ChangeId {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        ulid::Ulid::from_string(s)
            .map(|id| Self(id.to_string()))
            .map_err(|_| Error::InvalidChangeId(s.to_owned()))
    }
}

impl Serialize for ChangeId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ChangeId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let id = String::deserialize(deserializer)?;
        id.parse().map_err(serde::de::Error::custom)
    }
}

/// A snapshot of a working tree: normalized relative UNIX paths to content hashes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Manifest(
    /// The file paths and their content hashes.
    pub BTreeMap<String, Hash>,
);

impl Manifest {
    /// An empty manifest.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The number of files in the manifest.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the manifest has no files.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The content hash for `path`, if the file is in the manifest.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&Hash> {
        self.0.get(path)
    }

    /// Insert a file path and its content hash, returning the previous hash.
    pub fn insert(&mut self, path: impl Into<String>, hash: Hash) -> Option<Hash> {
        self.0.insert(path.into(), hash)
    }

    /// The files and their hashes, sorted by path.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Hash)> {
        self.0.iter().map(|(path, hash)| (path.as_str(), hash))
    }
}

/// A recorded snapshot: the change it belongs to, its parent, its manifest and its trace.
///
/// A revision is stored as an object, so it is addressed by the BLAKE3 hash of its
/// [encoding](Self::encode). The hash covers the change id, the parent's hash, the manifest's hash
/// and the trace, so it pins the whole history behind it: altering any earlier revision, manifest
/// or file changes every hash after it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Revision {
    /// The change this revision is a version of.
    pub change_id: ChangeId,
    /// The hash of the revision this one was created from, if any.
    pub parent: Option<Hash>,
    /// The hash of the manifest object in the object store.
    pub manifest: Hash,
    /// The trace describing the change.
    pub trace: Trace,
}

impl Revision {
    /// Create the first revision of a new change.
    #[must_use]
    pub fn new(parent: Option<Hash>, manifest: Hash, trace: Trace) -> Self {
        Self {
            change_id: ChangeId::new(),
            parent,
            manifest,
            trace,
        }
    }

    /// The bytes the revision is stored as: its JSON encoding.
    ///
    /// # Errors
    /// Returns an error if the trace cannot be encoded as JSON.
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        Ok(serde_json::to_vec(self)?)
    }

    /// The revision's hash: the BLAKE3 hash of its [encoding](Self::encode).
    ///
    /// # Errors
    /// Returns an error if the trace cannot be encoded as JSON.
    pub fn hash(&self) -> Result<Hash, Error> {
        Ok(Hash::of(self.encode()?))
    }
}

/// Metadata attached to every revision, written by a human or an agent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Trace {
    /// Human or agent plain-English summary of the change.
    pub summary: String,
    /// Prompt, task id, or trigger that produced the change.
    pub intent: Option<String>,
    /// Free-form JSON evidence, such as a tautology receipt or test exit code.
    pub verification: Option<serde_json::Value>,
    /// Arbitrary structured or unstructured context.
    pub extra: serde_json::Value,
}
