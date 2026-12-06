use super::super::{transition, SourceTransition};
use super::PreparedSourcePublication;
use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::controls::INTENT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

impl PreparedSourcePublication {
    pub(in crate::storage::maintenance::legacy::guard::mutation) fn prepare_transition(
        update: SourceTransition,
        memory: &CleanupMemory,
    ) -> Result<MemoryBox<Self>, FixedControlError> {
        let floor = memory
            .reserve(std::mem::size_of::<Self>() * 2 + 4096)
            .map_err(FixedControlError::Resource)?;
        let mut slot = [0; SLOT_BYTES];
        let mut intent = [0; INTENT_BYTES];
        let commit = transition::plan(&update, &mut slot, &mut intent)?;
        let commit_image = transition::commit_image(&update.binding.nonce, commit)?;
        MemoryBox::new(
            Self {
                update,
                slot,
                intent,
                commit_image,
                commit,
                _floor: floor,
            },
            memory,
        )
        .map_err(FixedControlError::Resource)
    }
}
