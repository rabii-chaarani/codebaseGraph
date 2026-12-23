use super::DirectWriteSession;
use std::path::PathBuf;

impl DirectWriteSession {
    pub(crate) fn phase_workspace_root(&self) -> PathBuf {
        self.store.layout.phase_workspace_root()
    }
    pub(crate) fn db_candidate_path(&self) -> PathBuf {
        self.store.layout.db_candidate_path()
    }

    pub(crate) fn manifest_candidate_path(&self) -> PathBuf {
        self.store.layout.manifest_candidate_path()
    }
}

use super::CandidateReservation;
use std::sync::Arc;
impl DirectWriteSession {
    pub(crate) fn candidate_reservation(&self) -> Option<Arc<CandidateReservation>> {
        self.reservation.clone()
    }
}
