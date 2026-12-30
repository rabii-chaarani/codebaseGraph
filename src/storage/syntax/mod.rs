//! Immutable syntax objects in a dedicated, caller-confined directory.
mod checked;
#[cfg(test)]
mod checked_tests;
mod files;
mod inventory;
mod journal;
mod owner;
pub(crate) use owner::{owner_receipt, verify_owner};
#[cfg(test)]
mod tests;

use crate::{
    error::NativeError,
    hash::hex_lower,
    protocol::LanguageProfile,
    storage::atomic,
    tree_codec::{DecodedTree, TreeCodec},
};
use files::{Files, Reference};
use inventory::Inventory;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs::File, path::Path};

type Hash = [u8; 32];
type Result<T> = std::result::Result<T, NativeError>;
fn hash(bytes: &[u8]) -> Hash {
    Sha256::digest(bytes).into()
}
fn invalid() -> NativeError {
    NativeError::InvalidInput("invalid syntax generation or file identity".into())
}
fn require(ok: bool) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(invalid())
    }
}
fn recoverable(error: &NativeError) -> bool {
    matches!(error, NativeError::InvalidInput(_) | NativeError::Json(_))
        || matches!(error,NativeError::Io(e) if e.kind()==std::io::ErrorKind::NotFound)
}

/// One confined source with its trusted compiled grammar fingerprint.
#[derive(Clone)]
pub struct SyntaxInput {
    pub path: String,
    pub source: String,
    pub profile: LanguageProfile,
    pub fingerprint: Hash,
}

pub struct SyntaxRefresh {
    pub generation: Hash,
    pub parsed: usize,
    pub published: bool,
}

/// Offline read lease on one immutable inventory. No writer authority required.
pub struct SyntaxSnapshot {
    files: Files,
    _lease: File,
    generation: Hash,
    inventory: Inventory,
}
impl SyntaxSnapshot {
    pub fn open(root: &Path) -> Result<Self> {
        let files = Files::open(root, false)?;
        let active = files.active()?.ok_or_else(invalid)?;
        let (_lease, inventory) = files.manifest(active)?;
        Ok(Self {
            files,
            _lease,
            generation: active.digest,
            inventory,
        })
    }
    pub(crate) fn verify_receipts(&self) -> Result<()> {
        self.inventory.verify(&self.files)
    }
    pub fn generation(&self) -> Hash {
        self.generation
    }
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.inventory.files.iter().map(|e| e.path.as_str())
    }
    pub fn paths_for_kind(&self, kind: &str) -> Vec<&str> {
        self.inventory
            .kinds
            .get(kind)
            .into_iter()
            .flatten()
            .map(|&i| self.inventory.files[i].path.as_str())
            .collect()
    }
    pub(crate) fn identity(&self, path: &str) -> Result<(&str, &str)> {
        let entry = self.inventory.entry(path)?;
        Ok((&entry.key, &entry.profile.language))
    }
    pub(crate) fn indexed_files(&self) -> impl Iterator<Item = IndexedFile<'_>> {
        self.inventory.files.iter().map(|e| IndexedFile {
            path: &e.path,
            key: &e.key,
            profile: &e.profile,
            source: e.source,
            fingerprint: e.fingerprint,
        })
    }
    pub fn tree(&self, path: &str) -> Result<DecodedTree> {
        self.inventory.tree(&self.files, path)
    }
}

pub(crate) struct Writer<'a> {
    root: &'a Path,
    files: Files,
    lease: File,
    base: Option<Reference>,
}
pub(crate) fn ready_for_cleanup(path: &Path) -> bool {
    Writer::for_cleanup(path)
        .and_then(|writer| writer.retirement_ready())
        .is_ok()
}

impl<'a> Writer<'a> {
    pub(in crate::storage) fn for_cleanup(root: &'a Path) -> Result<Self> {
        require(crate::storage::inventory::real_path(root))?;
        let files = Files::open(root, true)?;
        let lease = files.0.open_existing(files::LOCK)?;
        lease.try_lock().map_err(|_| invalid())?;
        Self::locked(root, files, lease)
    }

    pub(crate) fn acquire(root: &'a Path) -> Result<Self> {
        let files = Files::open(root, true)?;
        let lease = files.writer()?;
        Self::locked(root, files, lease)
    }
    fn locked(root: &'a Path, files: Files, lease: File) -> Result<Self> {
        let base = files.active()?;
        Ok(Self {
            root,
            files,
            lease,
            base,
        })
    }
    fn previous(&self) -> Result<Option<(File, Inventory)>> {
        match self.base.map(|id| self.files.manifest(id)).transpose() {
            Err(e) if recoverable(&e) => Ok(None),
            result => result,
        }
    }

    pub(crate) fn publish(self, inputs: Vec<SyntaxInput>) -> Result<SyntaxRefresh> {
        self.publish_checked(inputs, false, || Ok(()))
    }
}

#[derive(Clone, Copy)]
pub(crate) struct IndexedFile<'a> {
    pub path: &'a str,
    pub key: &'a str,
    pub profile: &'a LanguageProfile,
    pub source: Hash,
    pub fingerprint: Hash,
}
