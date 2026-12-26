use super::*;
pub(super) fn release_managed_validation_snapshot(
    read: ManagedReadSnapshot,
    session: &ManagedWriteSession,
    store: &ManagedStore,
    generation: &str,
) {
    drop(read);
    #[cfg(test)]
    POST_MANAGED_SNAPSHOT_DROP_HOOK.with(|hook| {
        if let Some(hook) = hook.take() {
            hook(session, store, generation);
        }
    });
    #[cfg(not(test))]
    let _ = (session, store, generation);
}
