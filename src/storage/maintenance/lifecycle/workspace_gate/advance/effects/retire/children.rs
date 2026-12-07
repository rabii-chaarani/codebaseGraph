use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::subject::Subject;
use super::entry;

const ORDER: [usize; 16] = [13, 14, 15, 8, 9, 10, 11, 12, 7, 5, 6, 3, 0, 4, 2, 1];

pub(super) fn remove(
    root: &RootedDirectory,
    subject: &Subject<'_>,
    guards: &mut [Option<FixedLockedFile>; 3],
    left: &mut usize,
    grant: &mut MutationGrant,
) -> Result<bool, FixedControlError> {
    // Empty declared directories first. The selector and stable locks are last.
    for index in ORDER {
        if subject.present & (1 << index) == 0 {
            continue;
        }
        if *left < 3 {
            return Ok(false);
        }
        entry::remove(root, subject.spec.entries[index], guards, index, grant)?;
        *left -= 3;
    }

    Ok(true)
}
