pub(super) mod binding;

use super::{Custody, PreparedLegacyStagingScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::lifecycle::controls::CommitFact;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) struct Accepted {
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) binding: Binding,
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) record: Record,
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) commit: CommitFact,
}

pub(super) fn read(
    prepared: &PreparedLegacyStagingScope,
    custody: &Custody,
    expected: Binding,
) -> Result<Accepted, FixedControlError> {
    let observed = prepared
        .observation
        .as_ref()
        .ok_or_else(|| invalid(Problem::Changed))?
        .verify(
            &custody.roots.root,
            custody.gate.file(),
            custody.owner.file(),
            &custody.state,
        )?;
    if observed.binding != expected
        || observed.record.member != custody.roots.staging.identity()
        || observed.record.database.is_some()
        || observed.record.manifest.is_some()
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(Accepted {
        binding: observed.binding,
        record: observed.record,
        commit: observed.commit,
    })
}
