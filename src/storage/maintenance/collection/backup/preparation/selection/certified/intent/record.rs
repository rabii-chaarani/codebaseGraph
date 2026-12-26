use crate::storage::maintenance::collection::backup::{
    changed, BackupPlan, BackupRestoreRecord, FileIdentity, FixedControlError,
};

pub(super) fn planned(
    plan: &BackupPlan,
    epoch: u64,
    operation: [u8; 32],
    name: [u8; 128],
) -> BackupRestoreRecord {
    BackupRestoreRecord {
        stage: 1,
        source_epoch: epoch,
        root: plan.root,
        shard: plan.shard,
        source: plan.source,
        payload: plan.payload,
        digest: plan.payload_sha256,
        destination: FileIdentity::from_fixed_words(0, 0),
        operation,
        name,
        name_len: plan.address.name().len() as u8,
    }
}

pub(super) fn nonce() -> Result<[u8; 32], FixedControlError> {
    let mut operation = [0; 32];
    getrandom::fill(&mut operation).map_err(|_| changed())?;
    if operation == [0; 32] {
        return Err(changed());
    }
    Ok(operation)
}
