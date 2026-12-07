use crate::error::NativeError;
use crate::storage::direct::DirectStore;
use crate::storage::inventory::same_physical_path;
use crate::storage::layout::root::FreshReferenceRoot;
use crate::storage::locks::WriterLease;
use {
    crate::storage::maintenance::lifecycle::ownership::initialize_fresh_reference_domain,
    crate::storage::maintenance::lifecycle::ownership::register_direct_pair,
    crate::storage::maintenance::lifecycle::ownership::ArtifactUseLease,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
};

impl DirectStore {
    pub(super) fn retain_producer_guards(
        &self,
        mut writer: WriterLease,
        fresh: Option<&FreshReferenceRoot>,
    ) -> Result<WriterLease, NativeError> {
        register_direct_pair(&self.layout)?;
        self.retain_database_guards(&mut writer)?;
        ArtifactUseLease::ensure_root(&self.layout.artifact_root_path())?;
        let domain = ReferenceDomain::direct(&self.layout)?;
        // Creation of the database parent cannot vouch for an existing manifest elsewhere.
        if let Some(fresh) = fresh.filter(|root| self.manifest_is_in(root)) {
            initialize_fresh_reference_domain(&domain, fresh, &writer)?;
        }
        writer.retain(ArtifactUseLease::acquire_in_domain(&domain)?.into_lock());
        Ok(writer)
    }

    fn manifest_is_in(&self, root: &FreshReferenceRoot) -> bool {
        self.layout
            .manifest_path()
            .parent()
            .is_some_and(|parent| same_physical_path(root.path(), parent))
    }
}
