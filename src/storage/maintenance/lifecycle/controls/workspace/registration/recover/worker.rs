//! The caller authenticates a v2 launch and proves containment empty before
//! presenting its startup binding. Never discover a replacement by name.
use super::{
    admit, NativeError, Path, ReferenceDomain, ReferenceMutation, WorkspaceRegistration,
    WorkspaceStartupBinding,
};
use crate::storage::{
    locks::{path_identity, try_open_existing_locked, LockMode, LockedFile, RootedDirectory},
    maintenance::lifecycle::controls::{
        invalid_control_io, workspace::domain, WorkspaceDisposition, WORKSPACE_DOMAIN_NAME,
    },
};

impl WorkspaceRegistration {
    /// Only a verified Building workspace blocked on a lease returns Ok(None).
    /// A completed seal can instead be collected by ordinary maintenance.
    pub(in crate::storage::maintenance) fn seal_recovered_worker(
        root: &Path,
        domain: &ReferenceDomain,
        startup: &WorkspaceStartupBinding,
    ) -> Result<Option<Self>, NativeError> {
        let registration = Self::new(startup.clone(), domain);
        registration.verify_worker(root)?;
        let Some(owner) = try_open_existing_locked(&root.join("lease.lock"), LockMode::Exclusive)?
        else {
            startup.check_building()?;
            return Ok(None);
        };
        let Some(mutation) = ReferenceMutation::try_begin_in_domain(domain)? else {
            startup.check_building()?;
            return Ok(None);
        };
        admit::verify(&registration, domain, &owner, &mutation, 2)?;
        if !registration.terminal_complete()?
            && !registration.seal_empty_worker(
                &owner,
                &mutation,
                WorkspaceDisposition::PublishedConsumed,
            )?
        {
            return Ok(None);
        }
        Ok(Some(registration))
    }

    /// False denotes a verified Building worker blocked on a terminal gate.
    pub(crate) fn seal_empty_worker(
        &self,
        owner: &LockedFile,
        mutation: &ReferenceMutation<'_>,
        disposition: WorkspaceDisposition,
    ) -> Result<bool, NativeError> {
        match self.terminal(owner, mutation, disposition) {
            Ok(()) => Ok(true),
            Err(error) if Self::gate_busy(&error) => {
                self.verify_worker(&self.startup.root)?;
                self.startup.check_building()?;
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }

    fn verify_worker(&self, root: &Path) -> Result<(), NativeError> {
        let domain = self.domain();
        if self.startup.root != root
            || self.startup.scope.kind != 2
            || self.startup.gate != domain.workspace_startup_path()
            || path_identity(&self.startup.gate)? != self.startup.scope.startup_gate
            || root.parent() != domain.workspace_registry(2, None).as_deref()
            || path_identity(&root.join(".workspace-writers.lock"))? != self.startup.scope.writers
            || !self.revalidate()?
            || !domain.revalidate()?
            || !self.worker_domain_matches(domain)?
        {
            return Err(invalid_control_io().into());
        }
        Ok(())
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
