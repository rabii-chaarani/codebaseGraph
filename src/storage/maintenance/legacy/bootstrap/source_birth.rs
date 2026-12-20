mod image;
mod prepare;
mod promotion;
mod publish;

use crate::storage::maintenance::{
    collection::budget::{MemoryBox, MemoryReservation},
    legacy::guard::{SourceCreationCapsule, SOURCE_CAPSULE_BYTES},
};

pub(super) struct PreparedSourceBirth {
    pub(super) capsule: SourceCreationCapsule,
    capsule_image: [u8; SOURCE_CAPSULE_BYTES],
    promotion: Option<MemoryBox<promotion::PreparedPromotion>>,
    pub(super) pending: bool,
    _floor: MemoryReservation,
}
