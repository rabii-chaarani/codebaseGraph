use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::collection::scheduler::TargetBinding;
use crate::storage::maintenance::lifecycle::admission::PreparedLegacyConfirmationSource;

mod launch;
mod observe;

pub(super) struct StartupBinding {
    binding: TargetBinding,
    source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
}
