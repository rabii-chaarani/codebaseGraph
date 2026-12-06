use crate::error::NativeError;
use crate::storage::locks::{path_identity, FileIdentity};
use std::path::Path;

use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use crate::storage::maintenance::lifecycle::controls::RootPublicationLease;

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance::lifecycle::generations::publication) struct Publisher<'a> {
    pub(in crate::storage::maintenance::lifecycle::generations::publication) scope:
        RootOriginBinding,
    pub(in crate::storage::maintenance::lifecycle::generations::publication) writer_path: &'a Path,
}

impl Publisher<'_> {
    pub(in crate::storage::maintenance::lifecycle::generations::publication) fn writer_identity(
        &self,
    ) -> Result<FileIdentity, NativeError> {
        path_identity(self.writer_path)
    }
}

pub(super) fn observe<'a>(
    lease: &RootPublicationLease<'_, '_>,
    writer_path: &'a Path,
) -> Publisher<'a> {
    Publisher {
        writer_path,
        scope: RootOriginBinding {
            root: lease.binding().root,
            coordination: lease.binding().coordination,
            cohort: lease.root_cohort_identity(),
            publication_binding: lease.publication_binding_identity(),
            incarnation: lease.binding().incarnation,
        },
    }
}
