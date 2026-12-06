use crate::storage::maintenance::legacy::association::{
    File, Path, ReferenceEpoch, RootedDirectory,
};

mod bind;
mod initial;
mod stamps;

pub(super) struct Inputs<'a> {
    pub(super) database: File,
    pub(super) manifest: File,
    pub(super) artifact_root: RootedDirectory,
    pub(super) artifact_root_path: &'a Path,
    pub(super) repository_root: &'a Path,
    pub(super) source_epoch: ReferenceEpoch,
}

pub(super) use bind::prepare;
