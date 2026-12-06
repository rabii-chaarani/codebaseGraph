use std::fs::File;

use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::lifecycle::controls::PublisherBinding,
    crate::storage::maintenance::lifecycle::controls::BINDING_BYTES,
};

use super::super::errors::fixed_invalid;
use super::super::read::image;

pub(in crate::storage::maintenance::lifecycle::workspace_gate) fn decode(
    file: &File,
) -> Result<PublisherBinding, FixedControlError> {
    PublisherBinding::decode(&image::<BINDING_BYTES>(file)?).map_err(|_| fixed_invalid())
}
