use crate::storage::locks::{FileIdentity, FixedControlError};
use crate::storage::maintenance::lifecycle::controls::PublisherBinding;

use super::super::super::super::super::errors::fixed_invalid;
use super::super::super::super::names::{DATA, SELECTOR};

pub(super) fn checked(
    binding: &PublisherBinding,
    index: usize,
) -> Result<(&'static [u8], FileIdentity), FixedControlError> {
    Ok(match index {
        0 => (SELECTOR, binding.selector),
        1 => (DATA[0], binding.data[0]),
        2 => (DATA[1], binding.data[1]),
        _ => return Err(fixed_invalid()),
    })
}
