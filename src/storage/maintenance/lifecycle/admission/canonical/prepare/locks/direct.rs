use crate::storage::maintenance::lifecycle::admission::{
    invalid, ownership, AdmissionError, FixedControlScratch, Problem,
};

use super::{entry, Captured};
use crate::storage::inventory::DirectPair;

pub(super) fn extend(
    result: &mut Captured,
    pair: &DirectPair,
    scratch: &mut FixedControlScratch,
) -> Result<(), AdmissionError> {
    for resource in [&pair.database, &pair.manifest] {
        let (parent, basename) = ownership::database_lock_path(resource, false)
            .map_err(|_| invalid(Problem::InvalidPath))?;
        for path in [parent.join(".database-use-family.lock"), basename] {
            let entry = entry::prepare(path, scratch)?;
            let identity = entry.stamp.map(|stamp| stamp.identity());
            if result
                .entries
                .iter()
                .flatten()
                .all(|old| old.stamp.map(|stamp| stamp.identity()) != identity)
            {
                result.push(entry);
            }
        }
    }
    Ok(())
}
