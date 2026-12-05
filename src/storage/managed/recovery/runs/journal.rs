use super::is_not_found_error;
use crate::error::NativeError;
use crate::storage::run_workspace::{RunJournal, RunPhase};
use std::{fs, path::Path};

pub(super) fn read_current_journal(
    path: &Path,
    name: &str,
) -> Result<Option<RunJournal>, NativeError> {
    match read_run_journal_or_default(path, name) {
        Ok(journal) => Ok(Some(journal)),
        Err(error) if is_not_found_error(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

fn read_run_journal_or_default(path: &Path, name: &str) -> Result<RunJournal, NativeError> {
    let journal_path = path.join("journal.json");
    let text = match fs::read_to_string(&journal_path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(RunJournal {
                run_id: name.trim_start_matches("run-").to_string(),
                phase: RunPhase::CleanupPending,
                base_generation_id: None,
                candidate_generation_id: None,
                active_generation_id: None,
                last_error: Some("missing journal".to_string()),
            });
        }
        Err(error) => return Err(error.into()),
    };
    Ok(serde_json::from_str(&text)?)
}
