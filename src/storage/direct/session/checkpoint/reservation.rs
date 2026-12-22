use super::*;
use crate::storage::locks::file_identity;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

mod complete;
mod create;

/// A single Direct build owns this reservation. Before schema creation the
/// parent handle prevents identity reuse. Only a successful schema phase can
/// install the original database pin, which remains live until session end.
#[derive(Debug)]
pub(crate) struct CandidateReservation {
    pub(super) parent: File,
    pub(super) path: PathBuf,
    pub(super) database: OnceLock<File>,
}

pub(super) fn vacant(root: &crate::storage::locks::RootedDirectory, path: &Path) -> bool {
    matches!(root.open_metadata_file(binding::name(path)),Err(e) if e.kind()==std::io::ErrorKind::NotFound)
}
