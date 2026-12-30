//! Fixed-size epoch record framing and read-only validation of its root.

mod birth;
mod checkpoint;
mod codec;
mod observe;
mod root;

pub(super) use codec::{encode_reference_epoch, read_reference_epoch};
pub(super) use root::epoch_root_matches;

pub(super) use birth::initialize;
pub(crate) use observe::observe_reference_epoch;
pub(super) use observe::observe_with_root_use;
