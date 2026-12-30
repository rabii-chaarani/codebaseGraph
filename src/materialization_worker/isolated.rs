use super::*;
pub(super) fn execute_isolated_worker(
    options: &MaterializeOptions,
    candidate_paths: Option<Vec<String>>,
    mut worker_pid: impl FnMut(Option<u32>),
    should_cancel: impl Fn() -> bool,
    wait_for_lock: bool,
    executable: &Path,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    let identity = crate::api::context::RepositoryIdentity::capture(&options.selector())?;
    let lease = reservation::reserve(options, wait_for_lock, &should_cancel)?;
    let mut job = setup::setup(options, candidate_paths, &should_cancel)?;

    let child = spawn::prepare(&mut job, executable)?;
    let mut active = persist::record(job, child)?;
    let supervision = supervisor::run(
        &mut active.child,
        &should_cancel,
        &mut worker_pid,
        active.pid,
    )
    .map_err(|error| teardown::failed(&mut active, &mut worker_pid, error))?;
    let mut response = outcome::finish(&mut active, supervision, &mut worker_pid, options)?;
    drop(lease);
    if !should_cancel() {
        crate::api::complete_maintenance(&identity, &mut response);
    }
    Ok(response)
}
