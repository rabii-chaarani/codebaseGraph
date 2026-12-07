use crate::error::NativeError;

use super::super::super::{invalid, ReferenceActivity, ReferenceDomain};
use super::ArtifactUseLease;

impl ArtifactUseLease {
    pub(crate) fn bind_reference_domain(
        &mut self,
        domain: &ReferenceDomain,
    ) -> Result<(), NativeError> {
        self.revalidate()?;
        if domain.artifact_identity != Some(self.identity) {
            return Err(invalid("reference_artifact_domain_mismatch"));
        }
        self.reference_activity =
            ReferenceActivity::begin(&self.root, Some(domain), false, &self.lock)?;
        Ok(())
    }
    pub(crate) fn acquire_in_domain(domain: &ReferenceDomain) -> Result<Self, NativeError> {
        let mut lease = Self::acquire_shared(&domain.artifact_root)?;
        lease.bind_reference_domain(domain)?;
        Ok(lease)
    }
}
