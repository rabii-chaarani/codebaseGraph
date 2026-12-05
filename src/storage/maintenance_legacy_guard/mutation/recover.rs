mod application;
mod confirmed;

use super::super::super::locks::{FixedControlError, RootedDirectory};
use super::super::super::maintenance_budget::MutationGrant;
use super::super::slots::Images;
use std::fs::File;

pub(in crate::storage) fn recover_source_state(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
    owner_name: &[u8],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let nonce = confirmed::read(root, gate, state, owner_name)?;
    let mut images = Images::empty();
    images.read(state)?;
    application::apply(state, &images, nonce, grant)
}
