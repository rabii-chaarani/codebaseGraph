use super::super::{
    open_fixed_control, AdmissionError, FixedControlScratch, FixedFileStamp, Kind, PathBuf,
};
use super::Entry;

impl Entry {
    pub(in crate::storage::maintenance::lifecycle::admission) fn prepare(
        path: PathBuf,
        kind: Kind,
        optional: bool,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, AdmissionError> {
        let stamp = match open_fixed_control(&path, kind, false, scratch) {
            Ok(file) => Some(FixedFileStamp::capture(&file, kind)?),
            Err(AdmissionError::Io(error))
                if optional && error.kind() == std::io::ErrorKind::NotFound =>
            {
                None
            }
            Err(error) => return Err(error),
        };
        Ok(Self { path, kind, stamp })
    }
}
