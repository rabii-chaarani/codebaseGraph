use std::fs::File;

use crate::storage::locks::{write_fixed_range, FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::controls::PublisherBinding;

use super::super::step::WriteStep;

mod check;
mod open;

pub(super) fn apply(
    binding: &PublisherBinding,
    root: &RootedDirectory,
    selector: &File,
    step: &WriteStep,
    image: &[u8],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let opened = open::exact(binding, root, selector, step.file)?;
    let file = opened.file();
    write_fixed_range(file, step.offset, image, grant)?;
    check::written(file, step.offset, image)
}
