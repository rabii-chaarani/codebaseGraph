//! The caller authenticates a v2 launch and proves containment empty before
//! presenting its startup binding. Never discover a replacement by name.
use super::{
    admit, NativeError, Path, ReferenceDomain, ReferenceMutation, WorkspaceRegistration,
    WorkspaceStartupBinding,
};
use crate::storage::{
    locks::{try_open_existing_locked, LockMode, RootedDirectory},
    maintenance::lifecycle::controls::{
        workspace::domain, WorkspaceDisposition, WORKSPACE_DOMAIN_NAME,
    },
};

impl WorkspaceRegistration {
    pub(in crate::storage::maintenance) fn seal_recovered_worker(
        root: &Path,
        domain: &ReferenceDomain,
        startup: &WorkspaceStartupBinding,
    ) -> Option<Self> {
        let registration = Self::new(startup.clone(), domain);
        registration
            .recover_empty(root)
            .ok()?
            .then_some(registration)
    }

    fn recover_empty(&self, root: &Path) -> Result<bool, NativeError> {
        let domain = self.domain();
        if self.startup.root != root
            || self.startup.scope.kind != 2
            || self.startup.gate != domain.workspace_startup_path()
            || root.parent() != domain.workspace_registry(2, None).as_deref()
            || !self.revalidate()?
            || !domain.revalidate()?
        {
            return Ok(false);
        }
        if !self.worker_domain_matches(domain)? {
            return Ok(false);
        }
        let Some(owner) = try_open_existing_locked(&root.join("lease.lock"), LockMode::Exclusive)?
        else {
            return Ok(false);
        };
        let Some(mutation) = ReferenceMutation::try_begin_in_domain(domain)? else {
            return Ok(false);
        };
        admit::verify(self, domain, &owner, &mutation, 2)?;
        if !self.terminal_complete()? {
            self.terminal(&owner, &mutation, WorkspaceDisposition::PublishedConsumed)?;
        }
        Ok(true)
    }
    fn worker_domain_matches(&self, domain: &ReferenceDomain) -> Result<bool, NativeError> {
        let anchor =
            RootedDirectory::open_readonly_root(&self.startup.root, self.startup.scope.root)?;
        let Some(recorded) = domain::read(anchor.open_readonly_file(WORKSPACE_DOMAIN_NAME)?)?
        else {
            return Ok(false);
        };
        if !recorded.same_scope(domain)
            || recorded.artifact_root() != domain.artifact_root()
            || !recorded.revalidate()?
        {
            return Ok(false);
        }
        Ok(true)
    }
}
