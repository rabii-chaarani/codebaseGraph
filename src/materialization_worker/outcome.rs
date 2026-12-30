use super::owner::WorkspaceFinish;
use super::*;

pub(super) fn finish(
    active: &mut Active,
    supervision: ExitOutcome,
    worker_pid: &mut impl FnMut(Option<u32>),
    options: &MaterializeOptions,
) -> Result<(NativeSyntaxMaterializationResponse, bool), String> {
    if !supervision.containment_empty {
        worker_pid(None);
        return Err(containment_unknown_error(supervision.to_string()));
    }
    join_progress(active.progress.take());
    if supervision.cancelled {
        active.finish_workspace(false, worker_pid);
        return Err(materialization_cancelled_error());
    }

    let reported = active.job.workspace.join("result.json").exists();
    let result = read(&mut active.job, options, &supervision, reported);
    let authenticated = supervision.success && reported;
    let status = active.finish_workspace(authenticated && result.is_ok(), worker_pid);
    result.map(|mut response| {
        response.cleanup_pending |= status != WorkspaceFinish::Complete;
        (response, authenticated)
    })
}

impl Active {
    pub(super) fn finish_workspace(
        &mut self,
        collect: bool,
        worker_pid: &mut impl FnMut(Option<u32>),
    ) -> WorkspaceFinish {
        let status = match self.job.owner.take() {
            Some(owner) if collect => owner.collect_published(),
            owner => finish_empty_worker_workspace(owner, &self.job.workspace),
        };
        if status == WorkspaceFinish::Busy {
            worker_pid(None);
        } else {
            clear_worker_execution_state(
                &self.job.state_path,
                &self.descriptor.build_id,
                worker_pid,
            );
        }
        status
    }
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
