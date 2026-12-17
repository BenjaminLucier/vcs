//! A local repository: content-addressed objects (files, manifests and revisions) on the
//! filesystem and a head pointer under `.vcs`.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::model::Hash;
use crate::storage::{ObjectStore, RevisionStore};

/// The repository metadata directory, inside the working tree root.
pub const VCS_DIR: &str = ".vcs";

/// A local `vcs` repository rooted at a working tree.
#[derive(Debug, Clone)]
pub struct LocalStore {
    root: PathBuf,
}

impl LocalStore {
    /// Create (or reopen) a repository at `root`.
    ///
    /// # Errors
    /// Returns an error if the repository directories cannot be created.
    pub fn init(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        std::fs::create_dir_all(root.join(VCS_DIR).join("objects"))?;
        Ok(Self { root })
    }

    /// Open the repository at `root`.
    ///
    /// # Errors
    /// Returns [`Error::NotARepository`] if `root` has no `.vcs` directory.
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        if !root.join(VCS_DIR).is_dir() {
            return Err(Error::NotARepository(root));
        }
        Ok(Self { root })
    }

    /// Find the repository containing `start` by walking up its parents.
    ///
    /// # Errors
    /// Returns [`Error::NotARepository`] if no ancestor has a `.vcs` directory, or an I/O error
    /// if the current directory cannot be read.
    pub fn discover(start: impl AsRef<Path>) -> Result<Self> {
        let start = start.as_ref();
        let absolute = if start.is_absolute() {
            start.to_path_buf()
        } else {
            std::env::current_dir()?.join(start)
        };
        for dir in absolute.ancestors() {
            if dir.join(VCS_DIR).is_dir() {
                return Ok(Self {
                    root: dir.to_path_buf(),
                });
            }
        }
        Err(Error::NotARepository(start.to_path_buf()))
    }

    /// The working tree root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The repository metadata directory, `<root>/.vcs`.
    #[must_use]
    pub fn vcs_dir(&self) -> PathBuf {
        self.root.join(VCS_DIR)
    }

    fn object_path(&self, hash: &Hash) -> PathBuf {
        let hex = hash.to_hex();
        let (fan_out, rest) = hex.split_at(2);
        self.vcs_dir().join("objects").join(fan_out).join(rest)
    }

    fn head_path(&self) -> PathBuf {
        self.vcs_dir().join("HEAD")
    }
}

impl ObjectStore for LocalStore {
    fn put(&self, bytes: &[u8]) -> Result<Hash> {
        let hash = Hash::of(bytes);
        let path = self.object_path(&hash);
        if !path.exists() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, bytes)?;
        }
        Ok(hash)
    }

    fn get(&self, hash: &Hash) -> Result<Vec<u8>> {
        match std::fs::read(self.object_path(hash)) {
            Ok(bytes) if Hash::of(&bytes) == *hash => Ok(bytes),
            Ok(_) => Err(Error::CorruptObject(*hash)),
            Err(error) if error.kind() == ErrorKind::NotFound => Err(Error::ObjectNotFound(*hash)),
            Err(error) => Err(error.into()),
        }
    }

    fn contains(&self, hash: &Hash) -> Result<bool> {
        Ok(self.object_path(hash).is_file())
    }
}

impl RevisionStore for LocalStore {
    fn head(&self) -> Result<Option<Hash>> {
        match std::fs::read_to_string(self.head_path()) {
            Ok(text) => {
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    Ok(None)
                } else {
                    Ok(Some(trimmed.parse()?))
                }
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn set_head(&self, hash: &Hash) -> Result<()> {
        let path = self.head_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, format!("{hash}\n"))?;
        Ok(())
    }
}
