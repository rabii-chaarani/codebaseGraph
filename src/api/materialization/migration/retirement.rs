use super::*;
use crate::storage::maintenance::{self, collection::budget::CleanupMemory};
use std::sync::Arc;

const UNVERIFIED_PRIOR: &str = "unverified managed prior";

pub(crate) fn observe_before_dispatch(
    owner: &RepositoryIdentity,
) -> Result<authority::Predecessor> {
    authority::observe(owner)
}

pub(crate) fn complete_supervised(
    owner: &RepositoryIdentity,
    before: Result<authority::Predecessor>,
    response: &mut Response,
) {
    let checked = before.and_then(|base| {
        let current = authority::acquire(owner)?;
        if !current.verified_prior() {
            return Err(invalid(UNVERIFIED_PRIOR));
        }
        if !current.matches(&base) {
            return Err(invalid(
                "legacy destination changed during worker execution",
            ));
        }
        Ok(current)
    });
    match checked {
        Ok(authority) => finish(owner, authority, response),
        Err(error) => {
            defer(response, error);
        }
    }
}

pub(super) fn finish(
    owner: &RepositoryIdentity,
    mut authority: authority::Authority,
    response: &mut Response,
) {
    if !authority.verified_prior() {
        defer(response, invalid(UNVERIFIED_PRIOR));
        return;
    }
    let pending = dispose(owner, &mut authority, response);
    // Controller admission obtains its own writer guard. Never wait on our lease.
    drop(authority);
    match pending {
        Ok(value) => {
            response.cleanup_pending |= value;
            if let Err(error) = collect_obsolete(owner, response) {
                defer(response, error);
            }
        }
        Err(e) => defer(response, e),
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
    // Startup already queues this pass. A second request can outlive the one-shot controller.
    controller.wait_for_first_attempt();
    runtime.stop_and_join();
    let result = controller.projection();
    response.cleanup_pending |= result.summary.pending;
    response.maintenance = Some(result.summary.clone());
    Ok(())
}

fn dispose(
    owner: &RepositoryIdentity,
    authority: &mut authority::Authority,
    response: &Response,
) -> Result<bool> {
    let (db, manifest) = owner.direct_pair();
    authority.validate(owner)?;
    let generation = response
        .active_generation
        .as_deref()
        .ok_or_else(|| invalid("missing syntax generation"))?;
    let memory = CleanupMemory::new(maintenance::MAINTENANCE_MEMORY_BYTES)
        .map_err(|_| invalid("retirement budget"))?;
    let target = owner
        .maintenance_target(&memory)
        .map_err(|_| invalid("retirement target"))?;
    let direct = authority.admitted_direct(owner);
    authority.release_recovery_guards();
    maintenance::retire_syntax_legacy(target.target(), &memory, &db, &manifest, direct, generation)
}
