use super::*;
pub(super) fn verified(
    session: &ManagedWriteSession,
    store: &ManagedStore,
    read: &ManagedReadSnapshot,
    published: &str,
    janitor: &mut ManagedJanitorReport,
) {
    let verified = NativeVerifiedGeneration {
        session,
        store,
        read,
        published,
    };
    if let Err(error) =
        crate::storage::maintenance::lifecycle::generations::seal_verified_generation(&verified)
    {
        janitor.record_generation_disposition_failure(error);
    }
}
