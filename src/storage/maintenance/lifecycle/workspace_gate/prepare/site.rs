use std::path::PathBuf;

use crate::storage::locks::{FileIdentity, RootedDirectory};

mod parent;
mod root;

pub(super) use parent::observe;

pub(super) struct Site<'a> {
    pub(super) directory: RootedDirectory,
    pub(super) parent: PathBuf,
    pub(super) identity: FileIdentity,
    pub(super) path_digest: [u8; 32],
    pub(super) name: &'a [u8],
}
