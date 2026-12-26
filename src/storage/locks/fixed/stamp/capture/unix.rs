use super::{
    File, FileIdentity, FixedControlError, FixedControlKind, FixedControlProblem, FixedFileStamp,
};

pub(super) fn capture(file: &File) -> Result<FixedFileStamp, FixedControlError> {
    use std::os::unix::fs::MetadataExt;
    let m = file.metadata()?;
    let actual = if m.is_file() {
        FixedControlKind::File
    } else if m.is_dir() {
        FixedControlKind::Directory
    } else {
        return Err(FixedControlError::Invalid(FixedControlProblem::WrongKind));
    };
    Ok(FixedFileStamp {
        identity: FileIdentity::from_fixed_words(m.dev(), m.ino()),
        kind: actual,
        len: m.len(),
        links: m.nlink(),
        modified: [m.mtime(), m.mtime_nsec()],
        changed: [m.ctime(), m.ctime_nsec()],
    })
}
