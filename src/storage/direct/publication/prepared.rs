use crate::error::NativeError;
use crate::storage::direct::bundle::{checksum::sha256_path, sidecar_checksums};
use crate::storage::direct::filesystem::ensure_regular_file;
use crate::storage::direct::journal::{DirectPublishJournal, DirectPublishPhase};
use crate::storage::direct::DirectStore;

impl DirectStore {
    pub(super) fn prepare_journal(&self) -> Result<DirectPublishJournal, NativeError> {
        let db_candidate_path = self.layout.db_candidate_path();
        let manifest_candidate_path = self.layout.manifest_candidate_path();
        ensure_regular_file(&db_candidate_path)?;
        ensure_regular_file(&manifest_candidate_path)?;

        Ok(DirectPublishJournal {
            phase: DirectPublishPhase::Prepared,
            db_path: self.layout.db_path().to_path_buf(),
            manifest_path: self.layout.manifest_path().to_path_buf(),
            db_sha256: sha256_path(&db_candidate_path)?,
            manifest_sha256: sha256_path(&manifest_candidate_path)?,
            sidecar_sha256: sidecar_checksums(&db_candidate_path)?,
            db_candidate_path,
            manifest_candidate_path,
        })
    }
}
