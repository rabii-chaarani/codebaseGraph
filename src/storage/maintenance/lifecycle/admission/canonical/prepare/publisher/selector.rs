use crate::storage::maintenance::lifecycle::admission::{
    invalid, AdmissionError, Entry, FixedControlScratch, Kind, Path, Problem,
};

use crate::storage::locks::FileIdentity;

pub(super) fn capture(
    root: &Path,
    identity: FileIdentity,
    scratch: &mut FixedControlScratch,
) -> Result<Entry, AdmissionError> {
    let selector = Entry::prepare(
        root.join(".publication.selector"),
        Kind::File,
        false,
        scratch,
    )?;
    if selector.stamp.unwrap().identity() != identity {
        return Err(invalid(Problem::Changed));
    }
    Ok(selector)
}
