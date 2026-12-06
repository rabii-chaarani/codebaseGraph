use crate::error::NativeError;
use crate::storage::locks::WriterLease;
use crate::storage::managed::ManagedStore;
use {
    crate::storage::maintenance::lifecycle::ownership::ArtifactUseLease,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
};

impl ManagedStore {
    pub(super) fn bind_artifact_use(
        &self,
        writer: &mut WriterLease,
    ) -> Result<ReferenceDomain, NativeError> {
        // Older roots can acquire their first use lock here. Observe the actual
        // scope afterward so a new run retains the current coordination stamp.
        let mut artifact_use = ArtifactUseLease::acquire_shared(&self.layout.artifacts_root())?;
        let domain = ReferenceDomain::managed(&self.layout)?;
        artifact_use.bind_reference_domain(&domain)?;
        writer.retain(artifact_use.into_lock());
        Ok(domain)
    }
}
