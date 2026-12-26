use super::*;
pub(super) fn record(mut job: Job, mut child: PreparedChild) -> Result<Active, String> {
    let descriptor = child.descriptor().clone();
    let pid = child.id();
    let mut progress = child.take_stdout().map(|stdout| {
        let progress_build_id = job.build_id.clone();
        thread::spawn(move || drain_progress(stdout, &progress_build_id))
    });
    // Persist the capability and native proof before allowing any build work.
    if let Err(error) = process_lifecycle::write_private_json(&job.state_path, &descriptor) {
        match child.terminate("state persistence failed") {
            Ok(outcome) if outcome.containment_empty => {
                join_progress(progress.take());
                finish_empty_worker_workspace(job.owner.take(), &job.workspace);
                return Err(format!("failed to record materialization worker state: {error}"));
            }
            _ => return Err(containment_unknown_error(format!(
                "failed to record materialization worker state and could not prove teardown: {error}"
            ))),
        }
    }

    Ok(Active {
        job,
        child,
        progress,
        descriptor,
        pid,
    })
}
