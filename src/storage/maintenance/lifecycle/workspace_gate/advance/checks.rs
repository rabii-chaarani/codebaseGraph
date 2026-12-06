use crate::storage::locks::{FixedControlError, FixedFileStamp};
use {
    crate::storage::maintenance::collection::budget::MutationGrant,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::subject::Subject;

mod absent;
mod present;

pub(super) fn run(
    subject: &Subject<'_>,
    observed: &[Option<FixedFileStamp>; 16],
    visit: &mut ReservedBytes,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    if let Some(root) = subject.root {
        present::check(root, subject, observed, visit, grant)
    } else {
        absent::check(subject, grant)
    }
}
