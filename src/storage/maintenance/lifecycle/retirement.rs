//! Incarnation-bound Direct read and rebuild state.
mod marker;
mod observation;
mod rebuild;

pub(crate) use self::observation::observe_direct;
pub(crate) use self::rebuild::mark_explicit_direct_rebuild_active;

use crate::error::NativeError;
use crate::storage::layout::direct::DirectLayout;

const BLOCK: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DirectDisposition {
    Untracked,
    Active,
    Retiring,
    Retired,
    Unknown,
}

fn invalid(message: &str) -> NativeError {
    NativeError::InvalidInput(message.to_owned())
}

#[cfg(test)]
mod tests;
