use {
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::RecoveryStep,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

use super::frames::Frames;

mod decode;
mod select;
mod state;
mod write;

pub(super) use select::select;
pub(super) use state::state;

pub(super) struct Selected<'a> {
    pub(super) fact: CommitFact,
    pub(super) slot: &'a [u8; SLOT_BYTES],
    recovery: RecoveryStep,
}
