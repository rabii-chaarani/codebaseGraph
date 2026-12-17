use super::*;
pub(super) fn verify(
    session: &ManagedWriteSession,
    store: &ManagedStore,
    read: &ManagedReadSnapshot,
    published_generation: &str,
    artifact_root: &std::path::Path,
    response: &NativeSyntaxMaterializationResponse,
    janitor: &mut ManagedJanitorReport,
) -> Result<(), String> {
    if read.generation_id != published_generation {
        let error = format!(
            "managed publish activated {}, but reopened generation was {}",
            published_generation, read.generation_id
        );
        return Err(error);
    }
    readback::verify(&read.db_path, &read.manifest_path, artifact_root, response)?;
    let recovery_complete = recover(session, store, janitor)?;
    session
        .check_active_generation(published_generation)
        .map_err(|error| error.to_string())?;
    if recovery_complete {
        seal::verified(session, store, read, published_generation, janitor);
    } else {
        status::defer(janitor);
    }
    Ok(())
}
fn recover(
    session: &ManagedWriteSession,
    _store: &ManagedStore,
    janitor: &mut ManagedJanitorReport,
) -> Result<bool, String> {
    #[cfg(test)]
    POST_MANAGED_VERIFICATION_HOOK.with(|hook| {
        if let Some(hook) = hook.take() {
            hook(session, _store);
        }
    });
    let reconciliation = session
        .reconcile_typed()
        .map_err(|error| format!("failed to reconcile managed storage cleanup: {error}"))?;
    #[cfg(test)]
    POST_MANAGED_RECONCILE_HOOK.with(|hook| {
        if let Some(hook) = hook.take() {
            hook(session, _store);
        }
    });
    let recovery_complete = reconciliation.recovery.observation_complete;
    janitor.merge_latest(reconciliation.janitor);
    Ok(recovery_complete)
}
