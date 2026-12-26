use super::Problem;
use crate::storage::locks::{FixedControlError as Error, RootedDirectory};
use sha2::{Digest, Sha256};
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::errors::native,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
};

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) fn require_managed(
    domain: &ReferenceDomain,
) -> Result<(), Error> {
    if domain.scope.kind != 1 || !domain.revalidate().map_err(native)? {
        return Err(Problem::Changed.into());
    }
    Ok(())
}

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) fn open_artifact(
    domain: &ReferenceDomain,
) -> Result<RootedDirectory, Error> {
    Ok(RootedDirectory::open_readonly_root(
        &domain.artifact_root,
        domain.artifact_identity.ok_or(Problem::Changed)?,
    )?)
}

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) fn scope_digest(
    domain: &ReferenceDomain,
) -> Result<[u8; 32], Error> {
    Ok(Sha256::digest(
        serde_json::to_vec(&domain.scope).map_err(|_| Error::Invalid(Problem::Changed))?,
    )
    .into())
}
