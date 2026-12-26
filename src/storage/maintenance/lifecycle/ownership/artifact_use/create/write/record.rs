use std::fs::File;

use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;

use super::super::super::super::ArtifactCohortRecord;

pub(super) fn publish(
    anchor: &RootedDirectory,
    record: &ArtifactCohortRecord,
) -> Result<File, NativeError> {
    let mut file = anchor.create_new(b".use-cohort.json")?;
    serde_json::to_writer(&mut file, record)?;
    file.sync_all()?;
    #[cfg(not(windows))]
    anchor.sync_namespace()?;
    #[cfg(windows)]
    {
        // Primary cohort creation accepts unsupported Windows directory
        // flushing. Publisher attestation has its own flush requirements.
        let _ = anchor.sync_namespace();
    }
    Ok(file)
}
