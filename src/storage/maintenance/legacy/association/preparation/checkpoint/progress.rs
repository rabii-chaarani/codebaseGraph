use crate::storage::maintenance::legacy::association::{
    chain_certificate, LegacyAssociationPreparation, LegacyIssue,
};

pub(super) struct Progress {
    pub(super) count: u64,
    pub(super) chain: [u8; 32],
    pub(super) loader_usable: bool,
}

pub(super) fn read(
    job: &LegacyAssociationPreparation,
    include_pending: bool,
) -> Result<Progress, LegacyIssue> {
    let mut progress = Progress {
        count: job.cache_count,
        chain: job.certificate,
        loader_usable: job.cache_loader_usable,
    };
    if include_pending {
        let pending = job.pending.as_ref().ok_or(LegacyIssue::Unknown)?;
        chain_certificate(&mut progress.chain, pending)?;
        progress.count = progress.count.checked_add(1).ok_or(LegacyIssue::Unknown)?;
        progress.loader_usable &= pending.loader_usable;
    }
    Ok(progress)
}
