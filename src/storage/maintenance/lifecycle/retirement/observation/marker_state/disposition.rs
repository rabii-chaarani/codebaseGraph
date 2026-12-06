mod observed_pair;

use super::{DirectDisposition, DirectLayout, NativeError};
use {
    crate::storage::maintenance::lifecycle::retirement::marker::codec::record::Phase,
    crate::storage::maintenance::lifecycle::retirement::marker::codec::record::Record,
};

pub(super) fn observe(
    layout: &DirectLayout,
    record: Record,
) -> Result<DirectDisposition, NativeError> {
    let (db, manifest) = observed_pair::read(layout)?;
    // A new public incarnation is never addressed by an old retirement record.
    // The explicit publisher writes ACTIVE for it; an untracked replacement is
    // conservatively Unknown and still receives the ordinary primary read.
    if db.is_some_and(|id| id != record.database)
        || manifest.is_some_and(|id| id != record.manifest)
    {
        return Ok(DirectDisposition::Unknown);
    }
    Ok(match record.phase {
        Phase::Active if db == Some(record.database) && manifest == Some(record.manifest) => {
            DirectDisposition::Active
        }
        Phase::Active => DirectDisposition::Unknown,
        Phase::Retiring => DirectDisposition::Retiring,
        Phase::Retired => DirectDisposition::Retired,
    })
}
