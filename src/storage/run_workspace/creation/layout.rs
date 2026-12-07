mod ownership;
mod root;

use crate::error::NativeError;
use crate::storage::run_workspace::RunWorkspace;
use std::{path::Path, sync::Arc};
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};

impl RunWorkspace {
    pub(super) fn open_fresh_root(
        runs_root: &Path,
        domain: Option<&ReferenceDomain>,
        mutation: Option<ReferenceMutation<'static>>,
        startup_held: bool,
    ) -> Result<Self, NativeError> {
        let (run_id, fresh) = root::create_unique_run_root(runs_root)?;
        let lease = ownership::new_run_lease(&fresh)?;
        let registration =
            ownership::register_fresh_run(&fresh, &lease, domain, mutation.as_ref(), startup_held);
        Ok(Self {
            root: fresh.path().to_owned(),
            run_id,
            lease: Some(Arc::new(lease)),
            finished: false,
            cleanup_barrier: None,
            _reference_mutation: mutation,
            workspace_registration: registration.map(Arc::new),
        })
    }
}
