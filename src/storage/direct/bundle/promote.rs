use super::{shadow::replace_with_shadow, sidecar_path};
use crate::error::NativeError;
use crate::storage::direct::filesystem::{ensure_regular_file, remove_if_safe};
use crate::storage::direct::journal::DirectPublishJournal;
use crate::storage::layout::sidecars::DIRECT_DB_SIDECAR_SUFFIXES;

pub(in crate::storage::direct) fn promote_database_bundle(
    journal: &DirectPublishJournal,
) -> Result<(), NativeError> {
    replace_with_shadow(&journal.db_candidate_path, &journal.db_path)?;

    for suffix in DIRECT_DB_SIDECAR_SUFFIXES {
        let from = sidecar_path(&journal.db_candidate_path, suffix);
        let to = sidecar_path(&journal.db_path, suffix);
        // A missing candidate can mean its rename already completed. Only the
        // journal determines whether this sidecar belongs to the new bundle.
        if journal.sidecar_sha256.contains_key(*suffix) {
            replace_with_shadow(&from, &to)?;
            ensure_regular_file(&to)?;
        } else if to.exists() {
            remove_if_safe(&to)?;
        }
    }
    Ok(())
}
