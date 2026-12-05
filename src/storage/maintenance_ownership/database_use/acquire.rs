use std::path::Path;

use crate::error::NativeError;
use crate::storage::maintenance_generation_gate::startup::{
    before_native_open, recheck_before_native,
};
use crate::storage::maintenance_legacy_guard::{
    before_native_open as before_legacy_native_open,
    recheck_before_native as recheck_legacy_native_open,
};

use super::DatabaseUseLease;

mod pin;

impl DatabaseUseLease {
    pub(crate) fn acquire_shared(database: &Path) -> Result<Self, NativeError> {
        let startup = before_native_open(database)?;
        let legacy_source = before_legacy_native_open(database)?;
        let lease = pin::acquire(database, legacy_source)?;
        lease.revalidate()?;
        recheck_before_native(startup.as_ref(), database)?;
        recheck_legacy_native_open(lease.legacy_source.as_ref(), database)?;
        drop(startup);
        Ok(lease)
    }
}
