use super::super::PreparedPromotion;
use crate::storage::locks::{replace_created_file_nonce, FixedControlError};
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;
use {
    crate::storage::maintenance::legacy::guard::write_range,
    crate::storage::maintenance::legacy::guard::SELECTOR,
    crate::storage::maintenance::legacy::guard::SLOT0,
    crate::storage::maintenance::legacy::guard::SLOT1,
    crate::storage::maintenance::legacy::guard::STATE_BYTES,
};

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
