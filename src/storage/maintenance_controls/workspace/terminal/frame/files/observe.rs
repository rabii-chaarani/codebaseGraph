use super::{Entry, FrameFiles, ENTRIES};
use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind, FixedControlScratch, FixedFileStamp,
};
use std::path::Path;

impl FrameFiles {
    pub(in super::super) fn capture(
        root: &Path,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, FixedControlError> {
        let paths = ENTRIES.map(|(_, name)| root.join(name));
        let mut stamps = [None; ENTRIES.len()];
        for (&(entry, _), path) in ENTRIES.iter().zip(&paths) {
            stamps[entry as usize] = capture(entry, path, scratch)?;
        }
        Ok(Self { paths, stamps })
    }
}

fn capture(
    entry: Entry,
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<Option<FixedFileStamp>, FixedControlError> {
    match open_fixed_control(path, FixedControlKind::File, false, scratch) {
        Ok(file) => Ok(Some(FixedFileStamp::capture(
            &file,
            FixedControlKind::File,
        )?)),
        Err(FixedControlError::Io(error))
            if matches!(entry, Entry::Barrier | Entry::Journal | Entry::Parent)
                && error.kind() == std::io::ErrorKind::NotFound =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}
