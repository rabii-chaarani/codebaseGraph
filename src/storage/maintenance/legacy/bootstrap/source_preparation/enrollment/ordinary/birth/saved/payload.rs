use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::bootstrap::Entry;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn verify(entries: &[Entry; 10], permission: &Record) -> Result<(), FixedControlError> {
    if permission.database != entries[4].stamp
        || permission.manifest != entries[5].stamp
        || permission.member
            != entries[3]
                .stamp
                .ok_or_else(|| invalid(Problem::Changed))?
                .identity()
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
