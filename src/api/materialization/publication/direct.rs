use super::*;
pub(super) fn publish_direct(
    db_path: PathBuf,
    manifest_path: PathBuf,
    artifact_root: PathBuf,
    mut session: DirectWriteSession,
    workspace: RunWorkspace,
    response: &mut NativeSyntaxMaterializationResponse,
) -> Result<(), String> {
    let workspace = journal::publish(workspace, &mut session)?;
    if let Err(error) = readback::verify(&db_path, &manifest_path, &artifact_root, response) {
        return Err(journal::abort(workspace, error.clone(), error));
    }
    completion::direct(
        response,
        session
            .take_retirement_issue()
            .map(|error| error.to_string()),
    );
    if !manifest_path.exists() {
        return Err(format!(
            "direct manifest publication did not produce {}",
            manifest_path.display()
        ));
    }
    completion::dispose(workspace, response);
    session.finish();
    Ok(())
}
