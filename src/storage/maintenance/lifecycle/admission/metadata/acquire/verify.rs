mod images;

use super::super::PreparedPrivateMetadata;
use super::{AdmissionError, MutationGrant};
use std::fs::File;

pub(super) fn recheck(
    owner: &mut PreparedPrivateMetadata,
    selector: &File,
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    for entry in [
        &owner.root,
        &owner.root_use,
        &owner.cohort,
        &owner.binding,
        &owner.selector,
        &owner.data[0],
        &owner.data[1],
        &owner.stream,
    ] {
        entry.check(&mut owner.scratch, grant)?;
    }
    images::verify(owner, selector, grant)?;
    owner.stream.stamp.unwrap().recheck(&owner.stream_file)
}
