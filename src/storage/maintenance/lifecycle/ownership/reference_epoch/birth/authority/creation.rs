use crate::storage::locks::path_identity;

use super::super::super::super::{ArtifactUseLease, ReferenceDomain, RootCreationAuthority};

pub(in crate::storage::maintenance::lifecycle::ownership::reference_epoch::birth) fn capture<'a>(
    domain: &ReferenceDomain,
    lease: &'a ArtifactUseLease,
    nonce: [u8; 32],
) -> Option<RootCreationAuthority<'a>> {
    let cohort = path_identity(&domain.artifact_root.join(".use-cohort.json")).ok()?;
    let binding = path_identity(&domain.artifact_root.join(".publication.binding")).ok()?;
    Some(RootCreationAuthority {
        lease,
        nonce,
        cohort,
        binding,
    })
}
