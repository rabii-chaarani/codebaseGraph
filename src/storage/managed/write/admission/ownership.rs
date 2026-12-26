mod artifact;

use crate::error::NativeError;
use crate::storage::layout::create_fresh_reference_root;
use crate::storage::locks::WriterLease;
use crate::storage::managed::ManagedStore;
use {
    crate::storage::maintenance::lifecycle::ownership::initialize_fresh_reference_domain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
};

impl ManagedStore {
    pub(super) fn prepare_writer(&self) -> Result<(WriterLease, ReferenceDomain), NativeError> {
        let fresh = create_fresh_reference_root(self.layout.storage_root())?;
        self.ensure_layout()?;
        let mut writer = self.open_writer_lock()?;
        let domain = ReferenceDomain::managed(&self.layout)?;
        if let Some(fresh) = &fresh {
            initialize_fresh_reference_domain(&domain, fresh, &writer)?;
        }
        let domain = self.bind_artifact_use(&mut writer)?;
        Ok((writer, domain))
    }
}
