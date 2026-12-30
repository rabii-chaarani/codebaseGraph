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
    let before = crate::api::observe_before_dispatch(&identity);
    let mut job = setup::setup(options, candidate_paths, &should_cancel)?;

    let child = spawn::prepare(&mut job, executable)?;
    let mut active = persist::record(job, child)?;
    let supervision = supervise(&mut active, &should_cancel, &mut worker_pid)?;
    let (mut response, authenticated) =
        outcome::finish(&mut active, supervision, &mut worker_pid, options)?;
    drop(lease);
    if authenticated && !should_cancel() {
        crate::api::complete_supervised(&identity, before, &mut response);
    } else {
        response.cleanup_pending = true;
    }
    Ok(response)
}

fn supervise(
    active: &mut Active,
    cancel: &impl Fn() -> bool,
    pid: &mut impl FnMut(Option<u32>),
) -> Result<ExitOutcome, String> {
    supervisor::run(&mut active.child, cancel, &mut *pid, active.pid)
        .map_err(|error| teardown::failed(active, pid, error))
}
