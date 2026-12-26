use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::NativeError;

use super::{absolute, invalid};

mod persist;

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct PairRegistration {
    pub(in crate::storage::maintenance::lifecycle::ownership) database: PathBuf,
    pub(in crate::storage::maintenance::lifecycle::ownership) manifest: PathBuf,
}

/// Stable registration records are evidence of possible overlap, never proof
/// of quiescence. Keep them after a session so an alternate pair cannot vanish
/// from the retirement decision as soon as its current reader exits.
pub(super) fn pair(database: &Path, manifest: &Path, first: PathBuf) -> Result<(), NativeError> {
    let second = manifest.parent().unwrap_or_else(|| Path::new(".")).join(
        first
            .file_name()
            .ok_or_else(|| invalid("registration_name_missing"))?,
    );
    let record = PairRegistration {
        database: absolute(database)?,
        manifest: absolute(manifest)?,
    };

    persist::register(&first, &record)?;
    persist::register(&second, &record)
}

pub(super) fn common_parent<'a>(database: &'a Path, manifest: &Path) -> Option<&'a Path> {
    database
        .parent()
        .filter(|parent| Some(*parent) == manifest.parent())
}
