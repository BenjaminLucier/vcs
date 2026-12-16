//! Storage traits: content objects, manifests, revisions and the head pointer.

use crate::error::Result;
use crate::model::{Hash, Manifest, Revision, RevisionId};

/// A content-addressed store of raw bytes.
pub trait ObjectStore {
    /// Store `bytes` and return their BLAKE3 hash.
    ///
    /// Storing content that is already present is a no-op.
    ///
    /// # Errors
    /// Returns an error if the content cannot be written.
    fn put(&self, bytes: &[u8]) -> Result<Hash>;

    /// Read the bytes stored under `hash`.
    ///
    /// # Errors
    /// Returns an error if the object is missing or cannot be read.
    fn get(&self, hash: &Hash) -> Result<Vec<u8>>;

    /// Whether the object `hash` is present.
    ///
    /// # Errors
    /// Returns an error if the store cannot be queried.
    fn contains(&self, hash: &Hash) -> Result<bool>;
}

/// A store of manifests, addressed by the hash of their JSON encoding.
///
/// Every [`ObjectStore`] is a manifest store: a manifest is stored as an object.
pub trait ManifestStore: ObjectStore {
    /// Store `manifest` and return the hash of its encoding.
    ///
    /// # Errors
    /// Returns an error if the manifest cannot be encoded or written.
    fn put_manifest(&self, manifest: &Manifest) -> Result<Hash> {
        let bytes = serde_json::to_vec(manifest)?;
        self.put(&bytes)
    }

    /// Read the manifest stored under `hash`.
    ///
    /// # Errors
    /// Returns an error if the object is missing, unreadable or not a manifest.
    fn get_manifest(&self, hash: &Hash) -> Result<Manifest> {
        let bytes = self.get(hash)?;
        Ok(serde_json::from_slice(&bytes)?)
    }
}

impl<T: ObjectStore + ?Sized> ManifestStore for T {}

/// A store of revision records and the current head pointer.
pub trait RevisionStore {
    /// Store `revision`.
    ///
    /// # Errors
    /// Returns an error if the revision cannot be written.
    fn put_revision(&self, revision: &Revision) -> Result<()>;

    /// Read the revision with `id`.
    ///
    /// # Errors
    /// Returns an error if the revision is missing or cannot be read.
    fn get_revision(&self, id: &RevisionId) -> Result<Revision>;

    /// The current head revision, if any revision has been recorded.
    ///
    /// # Errors
    /// Returns an error if the head pointer cannot be read.
    fn head(&self) -> Result<Option<RevisionId>>;

    /// Point head at `id`.
    ///
    /// # Errors
    /// Returns an error if the pointer cannot be written.
    fn set_head(&self, id: &RevisionId) -> Result<()>;
}
