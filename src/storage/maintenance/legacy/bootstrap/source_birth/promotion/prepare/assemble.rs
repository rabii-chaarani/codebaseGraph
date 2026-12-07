mod frame;

use super::{capture::Capture, PreparedPromotion};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::guard::SourceCreationCapsule;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

pub(super) fn boxed(
    captured: Capture,
    capsule: &SourceCreationCapsule,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedPromotion>, FixedControlError> {
    let frame = frame::prepare(&captured, capsule)?;
    captured.state_stamp.recheck(&captured.state)?;
    captured.gate_stamp.recheck(&captured.gate)?;
    captured.owner_stamp.recheck(&captured.owner)?;
    let floor = memory
        .reserve(std::mem::size_of::<PreparedPromotion>() * 2)
        .map_err(FixedControlError::Resource)?;
    MemoryBox::new(
        PreparedPromotion {
            image: frame.image,
            binding: frame.binding,
            state_stamp: captured.state_stamp,
            state_pin: captured.state,
            final_nonce: frame.final_nonce,
            _floor: floor,
        },
        memory,
    )
    .map_err(FixedControlError::Resource)
}
