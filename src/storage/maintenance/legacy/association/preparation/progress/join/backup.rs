use crate::storage::maintenance::legacy::association::{
    BackupCache, CleanupMemory, LegacyIssue, ReplayLegacyCertificates,
};

pub(super) fn loader_usable(
    backup: Option<BackupCache>,
    certificates: &dyn ReplayLegacyCertificates,
    memory: &CleanupMemory,
) -> Result<Option<bool>, LegacyIssue> {
    let Some(backup) = backup else {
        return Ok(None);
    };
    let mut usable = None;
    certificates.replay(memory, &mut |certificate| {
        if certificate.key == backup.key {
            if certificate.stamp != backup.stamp || usable.is_some() {
                return Err(LegacyIssue::Unknown);
            }
            usable = Some(certificate.loader_usable);
        }
        Ok(())
    })?;
    Ok(Some(usable.ok_or(LegacyIssue::Unknown)?))
}
