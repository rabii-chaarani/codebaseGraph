use crate::storage::maintenance::lifecycle::controls::WorkspaceDisposition;
use crate::storage::managed::publication::transaction::RunResolution;
use crate::storage::run_workspace::{RunJournal, RunPhase};

pub(super) fn resolved_disposition(resolution: RunResolution) -> (RunPhase, WorkspaceDisposition) {
    match resolution {
        RunResolution::Committed { .. } => {
            (RunPhase::Published, WorkspaceDisposition::PublishedConsumed)
        }
        RunResolution::Obsolete { .. } => {
            (RunPhase::Failed, WorkspaceDisposition::AbortedNotPublished)
        }
    }
}

pub(super) fn resolved_journal(
    journal: &RunJournal,
    phase: RunPhase,
    active_id: Option<&str>,
) -> RunJournal {
    RunJournal {
        run_id: journal.run_id.clone(),
        phase,
        base_generation_id: journal.base_generation_id.clone(),
        candidate_generation_id: journal.candidate_generation_id.clone(),
        active_generation_id: active_id.map(str::to_owned),
        last_error: None,
    }
}
