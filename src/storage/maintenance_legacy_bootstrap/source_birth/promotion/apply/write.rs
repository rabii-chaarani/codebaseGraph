use super::super::PreparedPromotion;
use crate::storage::locks::{replace_created_file_nonce, FixedControlError};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_guard::{write_range, SELECTOR, SLOT0, SLOT1, STATE_BYTES};
use std::fs::File;

pub(super) fn publish(
    state: &File,
    promotion: &PreparedPromotion,
    job: &[u8; 32],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    for (offset, end) in [
        (0, SLOT0),
        (SLOT0, SLOT1),
        (SLOT1, SELECTOR),
        (SELECTOR, STATE_BYTES),
    ] {
        write_range(
            state,
            offset,
            &promotion.image[offset as usize..end as usize],
            grant,
        )?;
    }
    grant.take_entry()?;
    replace_created_file_nonce(state, job, &promotion.final_nonce)?;
    grant.take_entry()?;
    state.sync_all()?;
    Ok(())
}
