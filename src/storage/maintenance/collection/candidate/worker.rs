//! Fast path for a completed worker. Use the same receipt and parent-intent
//! admissions as the scheduler. Leave busy or ambiguous work for a later pass.
use super::{prepare_terminal_output, CandidateReport, CleanupMemory, MemoryBox};
use crate::storage::maintenance::lifecycle::{
    controls::WorkspaceStartupBinding, ownership::ReferenceDomain,
};
use crate::storage::maintenance::{
    collection::budget::MutationGrant,
    lifecycle::{
        controls::{
            prepare_terminal_workspace_boxed, PreparedTerminalWorkspace, WorkspaceRegistration,
        },
        workspace_gate::{
            advance_workspace_root_removal, begin_workspace_root_removal,
            prepare_workspace_root_removal_boxed, WorkspaceRemovalProgress,
        },
    },
    MAINTENANCE_MEMORY_BYTES,
};
use std::path::Path;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum WorkerRecovery {
    Busy,
    Retained,
    Collected,
}

impl WorkerRecovery {
    pub(crate) fn is_busy(&self) -> bool {
        *self == Self::Busy
    }
}

impl WorkspaceRegistration {
    pub(crate) fn recover_finished_worker(
        root: &Path,
        domain: &ReferenceDomain,
        startup: &WorkspaceStartupBinding,
    ) -> WorkerRecovery {
        let worker = match Self::seal_recovered_worker(root, domain, startup) {
            Ok(Some(worker)) => worker,
            Ok(None) => return WorkerRecovery::Busy,
            Err(_) => return WorkerRecovery::Retained,
        };
        if worker.collect_finished_worker() {
            WorkerRecovery::Collected
        } else {
            WorkerRecovery::Retained
        }
    }

    pub(crate) fn collect_finished_worker(self) -> bool {
        let Ok(memory) = CleanupMemory::new(MAINTENANCE_MEMORY_BYTES) else {
            return false;
        };
        let Some(root) = self.finished_worker() else {
            return false;
        };
        self.consume_outputs(root, &memory).is_some()
    }
    fn prepared_worker(
        &self,
        root: &Path,
        memory: &CleanupMemory,
    ) -> Option<MemoryBox<PreparedTerminalWorkspace>> {
        let ready = prepare_terminal_workspace_boxed(root, self.domain(), memory).ok()?;
        self.owns_terminal(&ready).then_some(ready)
    }
    fn consume_outputs(&self, root: &Path, memory: &CleanupMemory) -> Option<()> {
        for _ in 0..64 {
            let ready = self.prepared_worker(root, memory)?;
            let mut report = CandidateReport::default();
            let Some(mut output) =
                prepare_terminal_output(ready, memory, &|| false, &mut report).ok()?
            else {
                return self.remove_finished_worker(root, memory);
            };
            output
                .advance(&mut MutationGrant::start(), &mut report)
                .ok()?;
        }
        None
    }
    fn remove_finished_worker(&self, root: &Path, memory: &CleanupMemory) -> Option<()> {
        crate::storage::maintenance::lifecycle::workspace_gate::finish_prior_removal(
            self.domain(),
            memory,
        )?;
        let mut ready = self.prepared_worker(root, memory)?;
        let scope = ready.removal_scope();
        let mut initial =
            prepare_workspace_root_removal_boxed(root, self.domain(), Some(&ready), memory).ok()?;
        begin_workspace_root_removal(&mut ready, &mut initial, &mut MutationGrant::start()).ok()?;
        drop(initial);
        drop(ready);
        for _ in 0..16 {
            let mut next =
                prepare_workspace_root_removal_boxed(root, self.domain(), None, memory).ok()?;
            if !next.matches_terminal(&scope) {
                return None;
            }
            let progress = advance_workspace_root_removal(
                &mut next,
                &mut MutationGrant::start(),
                0,
                &mut |_, _| Ok(()),
            )
            .ok()?;
            if progress == WorkspaceRemovalProgress::Complete {
                return Some(());
            }
        }
        None
    }
}
