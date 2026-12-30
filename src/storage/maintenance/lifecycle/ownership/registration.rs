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

/// A second registration in the same directory can name either resource
/// through a different spelling. Only admit the single unambiguous pair.
pub(in crate::storage::maintenance::lifecycle) fn single_registration(
    parent: &crate::storage::locks::RootedDirectory,
    layout: &crate::storage::layout::direct::DirectLayout,
) -> Result<bool, NativeError> {
    use std::io::Read;
    let path = layout.registration_path();
    let name = path
        .file_name()
        .ok_or_else(|| invalid("registration_name_missing"))?
        .as_encoded_bytes();
    let mut conflict = false;
    parent.visit_entries(&mut [0; 4096], &mut |entry| {
        conflict |= entry.starts_with(b".direct-registration-") && entry != name;
        Ok(())
    })?;
    if conflict {
        return Ok(false);
    }
    let file = parent.open_readonly_file(name)?;
    if file.metadata()?.len() > 65536 {
        return Ok(false);
    }
    let current: PairRegistration = serde_json::from_reader(file.take(65536))?;
    Ok(current.database == absolute(layout.db_path())?
        && current.manifest == absolute(layout.manifest_path())?)
}
