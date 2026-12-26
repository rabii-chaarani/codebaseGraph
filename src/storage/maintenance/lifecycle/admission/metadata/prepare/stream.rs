use super::super::super::{
    invalid, open_fixed_control, AdmissionError, Entry, FixedControlScratch, Kind, Path, Problem,
};
use crate::storage::maintenance::lifecycle::controls::PublisherBinding;
use std::fs::File;

pub(super) struct Stream {
    pub(super) entry: Entry,
    pub(super) file: File,
}

pub(super) fn observe(
    path: &Path,
    publisher: &PublisherBinding,
    scratch: &mut FixedControlScratch,
) -> Result<Stream, AdmissionError> {
    let entry = Entry::prepare(path.join(".publication.stream"), Kind::File, false, scratch)?;
    let stamp = entry.stamp.unwrap();
    if Some(stamp.identity()) != publisher.stream {
        return Err(invalid(Problem::Changed));
    }
    let file = open_fixed_control(&entry.path, Kind::File, true, scratch)?;
    stamp.recheck(&file)?;
    Ok(Stream { entry, file })
}
