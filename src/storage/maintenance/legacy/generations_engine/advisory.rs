use super::member;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use std::io;

mod directory;

/// Keep the smallest eligible name off-permit. Enrollment later verifies the
/// actual source and its bound mutation authority.
pub(super) fn select_generation_name(
    generations: &RootedDirectory,
    root: FileIdentity,
    current: &[u8],
    active_source: Option<LegacyClosedVersion>,
    name: &mut [u8; 128],
    len: &mut usize,
    cancel: &dyn Fn() -> bool,
) -> io::Result<()> {
    let mut scratch = [0; 4096];
    generations.visit_entries(&mut scratch, &mut |entry| {
        if cancel() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        if member::candidate(entry, current)
            && directory::eligible(generations, root, active_source, entry)?
        {
            member::retain_smallest(name, len, entry);
        }
        Ok(())
    })?;
    Ok(())
}
