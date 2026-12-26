mod epoch;

use crate::storage::locks::{FixedControlError, FixedControlKind, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::stream::source::active::ActiveSourceSnapshot;
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

impl ActiveSourceSnapshot {
    pub(crate) fn observe(
        database: &File,
        manifest: &File,
        cache: &RootedDirectory,
        domain: &ReferenceDomain,
        expected: &ReferenceEpoch,
        memory: &CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        let _floor = memory.reserve(4096).map_err(FixedControlError::Resource)?;
        epoch::require_current(domain, expected, memory)?;
        let database_stamp = FixedFileStamp::capture(database, FixedControlKind::File)?;
        let manifest_stamp = FixedFileStamp::capture(manifest, FixedControlKind::File)?;
        let epoch = epoch::fingerprint(expected);
        database_stamp.recheck(database)?;
        manifest_stamp.recheck(manifest)?;
        epoch::require_current(domain, expected, memory)?;
        Ok(Self {
            database: database_stamp,
            manifest: manifest_stamp,
            cache: cache.identity(),
            epoch,
        })
    }
}
