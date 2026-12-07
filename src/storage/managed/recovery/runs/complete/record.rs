mod outcome;

use self::outcome::{resolved_disposition, resolved_journal};
use super::RecoveredRun;
use crate::error::NativeError;
use crate::process_lifecycle::write_private_json_recorded;
use crate::storage::atomic::sync_dir;
use crate::storage::maintenance::lifecycle::controls::WorkspaceRegistration;
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;
use crate::storage::managed::publication::transaction::RunResolution;

pub(super) fn record_recovered_run(
    run: &RecoveredRun<'_>,
    registration: &WorkspaceRegistration,
    mutation: &ReferenceMutation<'_>,
    resolution: RunResolution,
    active_id: Option<&str>,
) -> Result<(), NativeError> {
    let (phase, disposition) = resolved_disposition(resolution);
    registration.source_change(&run.lease, mutation, false, true)?;
    // The old publishing journal is neither metadata ownership nor a
    // terminal receipt. Record the resolved journal under a new creator token.
    let resolved = resolved_journal(run.journal, phase, active_id);
    let publication = write_private_json_recorded(&run.path.join("journal.json"), &resolved)
        .map_err(NativeError::InvalidInput)?
        .ok_or_else(|| {
            NativeError::InvalidInput("recovered journal creation is unverified".into())
        })?;
    registration.record_metadata(&run.lease, mutation, &publication)?;
    sync_dir(run.path)?;
    registration.terminal(&run.lease, mutation, disposition)
}
