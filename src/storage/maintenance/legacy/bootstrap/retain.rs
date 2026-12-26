use crate::storage::locks::{FixedControlError, FixedControlKind as Kind, FixedFileStamp};
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;
use crate::storage::maintenance::legacy::guard::Record;
use crate::storage::maintenance::lifecycle::controls::CommitFact;

pub(super) fn publication(
    owner: &mut LegacySourceOwner,
    commit: CommitFact,
    record: Record,
) -> Result<(), FixedControlError> {
    owner.commit = commit;
    owner.record = record;
    owner.state_stamp = FixedFileStamp::capture(&owner.state_pin, Kind::File)?;
    Ok(())
}
