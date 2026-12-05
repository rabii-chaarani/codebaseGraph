mod direct;
mod managed;
mod recheck;

use super::LegacySourceUseGuard;
use crate::error::NativeError;
use std::path::{Path, PathBuf};

pub(crate) use recheck::recheck_before_native;

#[derive(Debug)]
pub(crate) struct LegacyNativeUseGuard {
    use_guard: LegacySourceUseGuard,
    database: PathBuf,
}

pub(crate) fn before_native_open(
    database: &Path,
) -> Result<Option<LegacyNativeUseGuard>, NativeError> {
    let Some(parent) = database.parent() else {
        return Ok(None);
    };
    if let Some(guard) = direct::observe(database, parent)? {
        return Ok(Some(guard));
    }
    managed::observe(database, parent)
}
