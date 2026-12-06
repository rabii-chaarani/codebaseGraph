mod apply;
pub(super) mod prepare;

use super::image::StateImage;
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance_budget::MemoryReservation;
use crate::storage::maintenance_legacy_guard::Binding;
use std::fs::File;

pub(super) struct PreparedPromotion {
    image: StateImage,
    binding: Binding,
    state_stamp: FixedFileStamp,
    state_pin: File,
    final_nonce: [u8; 32],
    _floor: MemoryReservation,
}
