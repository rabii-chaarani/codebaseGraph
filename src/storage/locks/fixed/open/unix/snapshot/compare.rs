use super::{FixedControlError, FixedControlProblem};

pub(super) fn verify(
    before: &libc::stat,
    opened: &libc::stat,
    after: &libc::stat,
    expected_type: libc::mode_t,
) -> Result<(), FixedControlError> {
    if expected_type == libc::S_IFREG && (opened.st_nlink != 1 || after.st_nlink != 1) {
        return Err(FixedControlProblem::Aliased.into());
    }
    let identity = (opened.st_dev, opened.st_ino);
    if identity != (before.st_dev, before.st_ino)
        || identity != (after.st_dev, after.st_ino)
        || opened.st_mode & libc::S_IFMT != expected_type
        || after.st_mode & libc::S_IFMT != expected_type
    {
        return Err(FixedControlProblem::Changed.into());
    }
    Ok(())
}
