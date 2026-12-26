use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, Entry, FixedControlScratch, Kind, PathBuf,
};

pub(super) fn prepare(
    path: PathBuf,
    scratch: &mut FixedControlScratch,
) -> Result<Entry, AdmissionError> {
    Entry::prepare(path, Kind::File, false, scratch)
}
