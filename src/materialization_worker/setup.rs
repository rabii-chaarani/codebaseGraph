use super::*;

pub(super) fn setup(
    options: &MaterializeOptions,
    candidate_paths: Option<Vec<String>>,
    should_cancel: &impl Fn() -> bool,
) -> Result<Job, String> {
    let build_id = managed_generation_id();
    let (workspace, worker_owner) = create_worker_workspace(options, &build_id)?;
    if should_cancel() {
        finish_empty_worker_workspace(worker_owner, &workspace);
        return Err(materialization_cancelled_error());
    }

    let (state_path, before_publication) =
        match write(options, candidate_paths, &workspace, &build_id) {
            Ok(setup) => setup,
            Err(error) => {
                finish_empty_worker_workspace(worker_owner, &workspace);
                return Err(error);
            }
        };

    Ok(Job {
        workspace,
        owner: worker_owner,
        state_path,
        before_publication,
        build_id,
    })
}
fn write(
    options: &MaterializeOptions,
    candidate_paths: Option<Vec<String>>,
    workspace: &Path,
    build_id: &str,
) -> Result<(PathBuf, Option<String>), String> {
    let request_path = workspace.join("request.json");
    // No containment exists before prepare; every error here can close the
    // actual registered owner without changing the primary error.
    let state_path = worker_state_path(options)?;
    let before_publication = publication_marker(options)?;
    write_worker_request(
        &request_path,
        &MaterializationWorkerRequest {
            version: WORKER_PROTOCOL_VERSION,
            build_id: build_id.to_string(),
            options: options.clone(),
            candidate_paths,
        },
    )?;

    Ok((state_path, before_publication))
}
