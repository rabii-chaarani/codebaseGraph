use std::path::Path;
use std::sync::Arc;

use crate::error::NativeError;
use crate::storage::locks::{open_shared_coordination, RootedDirectory};
use crate::storage::maintenance::legacy::guard::LegacyNativeUseGuard;

use super::super::super::{absolute, directory_identity};
use super::super::paths::database_lock_path;
use super::DatabaseUseLease;

pub(super) fn acquire(
    database: &Path,
    legacy_source: Option<LegacyNativeUseGuard>,
) -> Result<DatabaseUseLease, NativeError> {
    let (parent, path) = database_lock_path(database, true)?;
    let parent_identity = directory_identity(&parent)?;
    let parent_pin = RootedDirectory::open_readonly_root(&parent, parent_identity)?.pin_handle()?;
    let family = Arc::new(open_shared_coordination(
        &parent.join(".database-use-family.lock"),
    )?);
    let lock = Arc::new(open_shared_coordination(&path)?);
    Ok(DatabaseUseLease {
        resource: absolute(database)?,
        parent,
        parent_identity,
        family,
        lock,
        parent_pin,
        legacy_source,
    })
}
