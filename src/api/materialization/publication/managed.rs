use super::*;
pub(super) fn publish_managed(
    artifact_root: PathBuf,
    mut session: ManagedWriteSession,
    store: ManagedStore,
    response: &mut NativeSyntaxMaterializationResponse,
) -> Result<(), String> {
    let publication = session
        .publish_with_stats_typed(&response.graph_summary)
        .map_err(|error| format!("failed to publish managed graph generation: {error}"))?;
    let published_generation = publication.generation_id;
    let mut janitor = publication.janitor;
    let read = reopen(&store, &mut janitor)?;
    let outcome = reconcile::verify(
        &session,
        &store,
        &read,
        &published_generation,
        &artifact_root,
        response,
        &mut janitor,
    );
    // Release every generation/native-family reader before publishing
    // completion and releasing the writer to the bounded controller.
    release_managed_validation_snapshot(read, &session, &store, &published_generation);
    outcome.map_err(|error| append_managed_janitor_secondary(error, &mut janitor))?;
    status::managed(response, published_generation, janitor);
    session.finish_without_cleanup();
    Ok(())
}
fn reopen(
    store: &ManagedStore,
    janitor: &mut ManagedJanitorReport,
) -> Result<ManagedReadSnapshot, String> {
    store.open_read().map_err(|error| {
        append_managed_janitor_secondary(
            format!("failed to reopen managed graph generation: {error}"),
            janitor,
        )
    })
}
