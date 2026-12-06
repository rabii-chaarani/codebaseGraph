use super::super::super::LegacySourceOwner;
use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem, FixedFileStamp,
};
use crate::storage::maintenance::lifecycle::controls::CommitFact;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn removed(mut record: Record) -> Result<Record, FixedControlError> {
    record.phase = LegacyPhase::Removed;
    record.version = record
        .version
        .checked_add(1)
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    Ok(record)
}

pub(super) fn commit(
    owner: &mut LegacySourceOwner,
    record: Record,
    commit: CommitFact,
) -> Result<(), FixedControlError> {
    owner.commit = commit;
    owner.record = record;
    owner.state_stamp = FixedFileStamp::capture(&owner.state_pin, Kind::File)?;
    Ok(())
}
