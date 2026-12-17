//! Storage traits: content objects, manifests, revisions and the head pointer.

use crate::error::{Error, Result};
use crate::model::{Hash, Manifest, Revision};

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
    /// Implementations check that the bytes hash to `hash` before returning them.
    ///
    /// # Errors
    /// Returns [`Error::ObjectNotFound`] if the object is missing, [`Error::CorruptObject`] if
    /// its bytes do not match `hash`, or an error if it cannot be read.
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

/// A store of revisions and the current head pointer.
///
/// Revisions are objects, addressed by the hash of their [encoding](Revision::encode), so every
/// [`ObjectStore`] can hold them; an implementation adds only the head pointer.
pub trait RevisionStore: ObjectStore {
    /// Store `revision` and return its hash.
    ///
    /// # Errors
    /// Returns an error if the revision cannot be encoded or written.
    fn put_revision(&self, revision: &Revision) -> Result<Hash> {
        self.put(&revision.encode()?)
    }

    /// Read the revision stored under `hash`.
    ///
    /// # Errors
    /// Returns [`Error::RevisionNotFound`] if it is missing, [`Error::CorruptObject`] if its
    /// bytes do not match `hash`, or an error if it is unreadable or not a revision.
    fn get_revision(&self, hash: &Hash) -> Result<Revision> {
        let bytes = match self.get(hash) {
            Err(Error::ObjectNotFound(missing)) => return Err(Error::RevisionNotFound(missing)),
            other => other?,
        };
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// The hash of the current head revision, if any revision has been recorded.
    ///
    /// # Errors
    /// Returns an error if the head pointer cannot be read.
    fn head(&self) -> Result<Option<Hash>>;

    /// Point head at the revision `hash`.
    ///
    /// # Errors
    /// Returns an error if the pointer cannot be written.
    fn set_head(&self, hash: &Hash) -> Result<()>;
}
