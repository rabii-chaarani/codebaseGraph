mod fresh;

use super::super::super::super::{invalid, LockMode, Problem};
use super::super::super::PreparedPrivateMetadata;
use super::super::{AdmissionError, MutationGrant};
use super::{FixedLockedFile, Held};

pub(in crate::storage::maintenance::lifecycle::admission::metadata::acquire) fn acquire_root<'a>(
    prepared: &mut PreparedPrivateMetadata,
    borrowed: Option<&'a FixedLockedFile>,
    grant: &mut MutationGrant,
) -> Result<Held<'a>, AdmissionError> {
    let held = match borrowed {
        Some(lock) if lock.mode() == LockMode::Exclusive => Held::Borrowed(lock),
        Some(_) => return Err(invalid(Problem::Busy)),
        None => Held::Owned(fresh::lock(prepared, grant)?),
    };
    prepared
        .root_use
        .stamp
        .ok_or_else(|| invalid(Problem::InvalidRecord))?
        .recheck(held.file())?;
    if !held
        .guard()
        .matches_fixed_header(&prepared.coordination_header)?
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(held)
}
