//! Immutable syntax objects in a dedicated, caller-confined directory.
mod files;
mod inventory;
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
    pub fn generation(&self) -> Hash {
        self.generation
    }
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.inventory.files.keys().map(String::as_str)
    }
    pub fn paths_for_kind(&self, kind: &str) -> &[String] {
        self.inventory.kinds.get(kind).map_or(&[], Vec::as_slice)
    }
    pub fn tree(&self, path: &str) -> Result<DecodedTree> {
        self.inventory.tree(&self.files, path)
    }
}

pub(crate) struct Writer<'a> {
    root: &'a Path,
    files: Files,
    _lease: File,
}
impl<'a> Writer<'a> {
    pub(crate) fn acquire(root: &'a Path) -> Result<Self> {
        let files = Files::open(root, true)?;
        let _lease = files.writer()?;
        Ok(Self {
            root,
            files,
            _lease,
        })
    }
    pub(crate) fn publish(self, inputs: Vec<SyntaxInput>) -> Result<SyntaxRefresh> {
        let active = self.files.active()?;
        let old = match active.map(|id| self.files.manifest(id)).transpose() {
            Ok(value) => value,
            Err(e) if recoverable(&e) => None,
            Err(e) => return Err(e),
        };
        let (inventory, parsed) =
            Inventory::prepare(&self.files, old.as_ref().map(|(_, i)| i), inputs)?;
        let bytes = serde_json::to_vec(&inventory)?;
        require(bytes.len() <= files::LIMIT)?;
        let generation = hash(&bytes);
        let published = old.is_none() || !active.is_some_and(|id| id.digest == generation);
        if published {
            let next = self.files.install("generation", &bytes)?;
            atomic::sync_dir(self.root)?;
            require(self.files.active()? == active)?;
            atomic::write_bytes_atomically(&self.root.join("active"), &next.bytes())?;
        }
        Ok(SyntaxRefresh {
            generation,
            parsed,
            published,
        })
    }
}
