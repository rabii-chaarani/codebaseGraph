use std::path::Path;

use crate::error::NativeError;
use crate::storage::maintenance::legacy::guard::before_artifact_producer;

use super::super::ReferenceActivity;
use super::{create::directory, ArtifactUseLease};

mod created;
mod ownership;

impl ArtifactUseLease {
    pub(crate) fn acquire_shared(path: &Path) -> Result<Self, NativeError> {
        let root = directory::create(path)?;
        let created = root.created;
        let mut lease = ownership::open(root)?;
        lease.revalidate()?;
        if created {
            lease = created::complete(lease)?;
        }
        lease.legacy_source = before_artifact_producer(&lease.root)?;
        lease.reference_activity = ReferenceActivity::begin(&lease.root, None, false, &lease.lock)?;
        Ok(lease)
    }
}
