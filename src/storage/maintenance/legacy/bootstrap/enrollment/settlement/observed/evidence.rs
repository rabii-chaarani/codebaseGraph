mod current;
mod pending;

use super::{Permission, PreparedLegacyScope};
use crate::storage::locks::{FileIdentity, FixedControlError};
use crate::storage::maintenance::legacy::guard::Record;

pub(super) fn verify(
    prepared: &PreparedLegacyScope,
    identities: (FileIdentity, FileIdentity),
    permission: &Permission<'_>,
    record: &Record,
) -> Result<(), FixedControlError> {
    let cohort = permission.cohort.is_some();
    current::verify(prepared, identities, cohort, record)?;
    pending::verify(
        prepared,
        identities,
        cohort || permission.confirmation.is_some(),
        record,
    )
}
