use std::time::Duration;

use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::PreparedLegacyConfirmationSource;

use super::super::super::coalescing::DEFAULT_INTERVAL;
use super::super::super::TargetBinding;

pub(super) struct LaunchOptions {
    pub(super) binding: TargetBinding,
    pub(super) interval: Duration,
    pub(super) confirmation: bool,
    pub(super) source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
}

impl LaunchOptions {
    pub(super) fn confirmed(
        binding: TargetBinding,
        confirmation: bool,
        source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
    ) -> Self {
        Self {
            binding,
            interval: DEFAULT_INTERVAL,
            confirmation,
            source,
        }
    }
}
