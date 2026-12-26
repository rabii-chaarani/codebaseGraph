use crate::protocol::{MaintenanceAttempt, MaintenanceAttemptStatus};

use super::ControllerObservation;

pub(super) fn from_observation(observation: &ControllerObservation) -> Option<MaintenanceAttempt> {
    let started = observation.attempt_started_at_unix_ms?;
    let finished = observation.attempt_finished_at_unix_ms;
    Some(MaintenanceAttempt {
        started_at_unix_ms: started,
        finished_at_unix_ms: finished,
        status: finished.map(|_| status(observation)),
        attempted_entries: finished.and(observation.mutation_attempted_entries),
        deleted_entries: finished
            .and(observation.attempt_report)
            .and_then(|report| usize::try_from(report.reclaimed_entries).ok()),
        reclaimed_allocated_bytes: finished
            .and(observation.attempt_report)
            .and_then(|report| report.reclaimed_allocated_bytes),
        continuation_phase: None,
    })
}

fn status(observation: &ControllerObservation) -> MaintenanceAttemptStatus {
    if observation.error.is_some() {
        MaintenanceAttemptStatus::Invalid
    } else if observation.report.deferred {
        MaintenanceAttemptStatus::Deferred
    } else if observation.report.pending || !observation.report.observations_complete {
        MaintenanceAttemptStatus::Partial
    } else {
        MaintenanceAttemptStatus::Complete
    }
}
