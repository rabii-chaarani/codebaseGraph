use super::super::Witnesses;
use crate::storage::maintenance::legacy::association::{
    fixed, open_cache, LegacyCacheCertificate, LegacyIssue,
};

pub(super) fn require_current(
    held: &Witnesses<'_>,
    certificate: &LegacyCacheCertificate,
) -> Result<(), LegacyIssue> {
    let file = open_cache(held.root, certificate.key, held.backup)?;
    certificate.stamp.recheck(&file).map_err(fixed)
}
