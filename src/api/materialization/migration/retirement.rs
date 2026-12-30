use super::*;
use crate::storage::maintenance::{
    self,
    collection::{budget::CleanupMemory, scheduler::Trigger},
};
use std::sync::Arc;

pub(super) fn finish(
    owner: &RepositoryIdentity,
    mut authority: authority::Authority,
    response: &mut Response,
) {
    let (db, manifest) = owner.direct_pair();
    let pending = authority.validate(owner).and_then(|()| {
        authority.release_recovery_guards();
        maintenance::retire_syntax_legacy(
            &owner.repo_root,
            owner.storage_root.as_deref(),
            &db,
            &manifest,
        )
    });
    // Controller admission obtains its own writer guard. Never wait on our lease.
    drop(authority);
    match pending {
        Ok(value) => response.cleanup_pending = value,
        Err(e) => defer(response, e),
    }
}
pub(crate) fn complete_maintenance(owner: &RepositoryIdentity, response: &mut Response) {
    if let Err(e) = collect_obsolete(owner, response) {
        defer(response, e);
    }
}

fn defer(response: &mut Response, error: NativeError) {
    response.cleanup_pending = true;
    response
        .diagnostics
        .push(format!("Cleanup pending: {error}"));
}

fn collect_obsolete(owner: &RepositoryIdentity, response: &mut Response) -> Result<()> {
    owner.validate().map_err(invalid)?;
    let dir = syntax::checked_store(&owner.repo_root).map_err(|e| invalid(e.message))?;
    if !crate::storage::syntax::ready_for_cleanup(&dir) {
        return Err(invalid("unverified syntax publication"));
    }
    let snapshot = crate::api::SyntaxSnapshot::open(&dir)?;
    let generation = crate::hash::hex_lower(&snapshot.generation());
    if response.active_generation.as_deref() != Some(&generation) {
        return Err(invalid("generation changed before cleanup"));
    }
    let memory = CleanupMemory::new(maintenance::MAINTENANCE_MEMORY_BYTES)
        .map_err(|_| invalid("maintenance budget"))?;
    let target = owner
        .maintenance_target(&memory)
        .map_err(|_| invalid("maintenance target"))?;
    let dispatcher = Arc::new(crate::coordinator::ExecutionDispatcher::default());
    let (mut runtime, controller) =
        maintenance::start_controller(target, memory, dispatcher, false)
            .map_err(|_| invalid("maintenance unavailable"))?;
    controller.request(Trigger::Completion, false);
    controller.wait_for_first_attempt();
    runtime.stop_and_join();
    let result = controller.projection();
    response.cleanup_pending |= result.summary.pending;
    response.maintenance = Some(result.summary.clone());
    Ok(())
}
