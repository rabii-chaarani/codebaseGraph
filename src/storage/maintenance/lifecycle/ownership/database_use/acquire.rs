use std::path::Path;

use crate::error::NativeError;
use {
    crate::storage::maintenance::legacy::guard::before_native_open as before_legacy_native_open,
    crate::storage::maintenance::legacy::guard::recheck_before_native as recheck_legacy_native_open,
};
use {
    crate::storage::maintenance::lifecycle::generation_gate::startup::before_native_open,
    crate::storage::maintenance::lifecycle::generation_gate::startup::recheck_before_native,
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
