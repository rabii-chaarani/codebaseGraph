mod payload;

use super::PreparedLegacyScope;
use crate::storage::locks::{FixedControlError, FixedFileStamp};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::checked_entry;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

pub(super) struct Payload {
    pub(super) database: Option<FixedFileStamp>,
    pub(super) manifest: Option<FixedFileStamp>,
}

pub(super) fn read(
    prepared: &mut PreparedLegacyScope,
    phase: LegacyPhase,
    grant: &mut MutationGrant,
) -> Result<Payload, FixedControlError> {
    let captured = &mut prepared.captured;
    let scratch = &mut captured.scratch;
    if let Some((path, entry)) = &captured.controls.administration_selector {
        drop(checked_entry(path, *entry, scratch, grant)?);
    }
    if phase == LegacyPhase::Retiring {
        return Ok(Payload {
            database: None,
            manifest: None,
        });
    }
    let location = &prepared.location;
    let database = payload::read(&location.database, captured.entries[4], scratch, grant)?;
    let manifest = payload::read(&location.manifest, captured.entries[5], scratch, grant)?;
    Ok(Payload {
        database: Some(database),
        manifest: Some(manifest),
    })
}
