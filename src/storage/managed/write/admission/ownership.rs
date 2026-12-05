mod artifact;

use crate::error::NativeError;
use crate::storage::layout::root::create_fresh_reference_root;
use crate::storage::locks::WriterLease;
use crate::storage::maintenance_ownership::{initialize_fresh_reference_domain, ReferenceDomain};
use crate::storage::managed::ManagedStore;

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
