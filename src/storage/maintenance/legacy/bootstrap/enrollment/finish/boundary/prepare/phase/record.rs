mod leadership;
mod storage;

use super::{Payload, Permission, PreparedLegacyScope};
use crate::storage::locks::{FixedControlError, FixedLockedFile};
use {
    crate::storage::maintenance::legacy::bootstrap::enrollment::custody::Custody,
    crate::storage::maintenance::legacy::bootstrap::enrollment::settlement::facts::Accepted,
};

pub(super) fn update(
    prepared: &PreparedLegacyScope,
    custody: &Custody,
    root_use: &FixedLockedFile,
    accepted: &mut Accepted,
    payload: Payload,
    permission: &Permission<'_>,
) -> Result<(), FixedControlError> {
    leadership::prepare(
        prepared,
        accepted,
        permission.permits_creation(),
        permission.confirmation.as_ref(),
    )?;
    let identities = (
        custody.directories.artifact.identity(),
        custody.directories.member.identity(),
    );
    storage::capture(
        prepared,
        identities,
        root_use,
        &mut accepted.record,
        payload,
    )
}
