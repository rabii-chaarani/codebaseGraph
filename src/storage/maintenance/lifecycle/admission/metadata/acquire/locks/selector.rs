use super::super::super::super::{invalid, LockMode, Problem};
use super::super::super::PreparedPrivateMetadata;
use super::super::{AdmissionError, MutationGrant};
use super::{FixedLockedFile, Held};

pub(in crate::storage::maintenance::lifecycle::admission::metadata::acquire) fn acquire_selector<
    'a,
>(
    prepared: &mut PreparedPrivateMetadata,
    borrowed: Option<&'a FixedLockedFile>,
    grant: &mut MutationGrant,
) -> Result<Held<'a>, AdmissionError> {
    let held = match borrowed {
        Some(lock) => Held::Borrowed(lock),
        None => Held::Owned(prepared.selector.lock(&mut prepared.scratch, grant)?),
    };
    let stamp = prepared
        .selector
        .stamp
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    if !held
        .guard()
        .matches_fixed_current(&stamp, LockMode::Exclusive)?
    {
        return Err(invalid(Problem::Changed));
    }
    stamp.recheck(held.file())?;
    Ok(held)
}
