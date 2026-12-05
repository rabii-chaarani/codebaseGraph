use crate::storage::maintenance_admission::PreparedLegacyConfirmationSource;
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_scheduler::TargetBinding;

mod launch;
mod observe;

pub(super) struct StartupBinding {
    binding: TargetBinding,
    source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
}
