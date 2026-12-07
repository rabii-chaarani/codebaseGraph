use super::super::admission;
use super::{CandidateError, CandidatePreparationState, Work};
use crate::storage::maintenance::{collection, legacy};

pub(super) fn finish(
    selected: &mut Work,
    state: &mut CandidatePreparationState,
) -> Result<(), CandidateError> {
    match selected {
        Work::Legacy(work) => {
            legacy::engine::finish_work(work, &mut state.legacy_jobs).map_err(admission)
        }
        Work::Generation(work) => {
            collection::generation_engine::finish_work(work, &mut state.generations);
            Ok(())
        }
        Work::Backup(work) => {
            collection::backup::finish_work(work, &mut state.backup).map_err(admission)
        }
        _ => Ok(()),
    }
}
