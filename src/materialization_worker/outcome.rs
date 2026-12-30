use super::*;

pub(super) fn finish(
    active: &mut Active,
    supervision: ExitOutcome,
    worker_pid: &mut impl FnMut(Option<u32>),
    options: &MaterializeOptions,
) -> Result<(NativeSyntaxMaterializationResponse, bool), String> {
    worker_pid(None);
    if !supervision.containment_empty {
        return Err(containment_unknown_error(supervision.to_string()));
    }
    join_progress(active.progress.take());
    if supervision.cancelled {
        finish_empty_worker_workspace(active.job.owner.take(), &active.job.workspace);
        clear_worker_execution_state(
            &active.job.state_path,
            &active.descriptor.build_id,
            worker_pid,
        );
        return Err(materialization_cancelled_error());
    }

    let reported = active.job.workspace.join("result.json").exists();
    let result = read(&mut active.job, options, &supervision, reported);
    remove_worker_state(&active.job.state_path, &active.descriptor.build_id);
    let authenticated = supervision.success && reported;
    finish_workspace(&mut active.job, result, authenticated)
        .map(|response| (response, authenticated))
}
fn finish_workspace(
    job: &mut Job,
    mut outcome: Result<NativeSyntaxMaterializationResponse, String>,
    success: bool,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    match (&mut outcome, job.owner.take()) {
        (Ok(response), Some(owner)) if success => {
            response.cleanup_pending |= !owner.collect_published();
        }
        (_, owner) => finish_empty_worker_workspace(owner, &job.workspace),
    }
    outcome
}
fn read(
    job: &mut Job,
    options: &MaterializeOptions,
    supervision: &ExitOutcome,
    reported: bool,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    let result_path = job.workspace.join("result.json");
    let stderr_path = job.workspace.join("stderr.log");
    let outcome = if reported {
        read_worker_result(&result_path, &job.build_id).and_then(|result| result.outcome)
    } else if supervision.success {
        reconcile_completed_publication(options, job.before_publication.take(), &job.build_id)
    } else {
        let error = bounded_child_error(&fs::read(stderr_path).unwrap_or_default());
        Err(format!(
            "materialization worker exited with {supervision}: {error}"
        ))
    };
    outcome.map(|mut response| {
        response.phase_high_water_marks.insert(
            "materialization_worker_rss".to_string(),
            supervision.high_water_bytes,
        );
        response
    })
}
