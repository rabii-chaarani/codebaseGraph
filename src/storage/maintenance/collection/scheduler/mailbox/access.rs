use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::PreparedLegacyConfirmationSource;

use super::super::control::Control;
use super::super::TargetBinding;
use super::Mailbox;

impl Mailbox {
    pub(in crate::storage::maintenance::collection::scheduler) fn starting(
        binding: TargetBinding,
        interval: Duration,
        confirmation: bool,
        source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
    ) -> Self {
        Self {
            control: Mutex::new(Control::starting(binding, interval, confirmation, source)),
            wake: Condvar::new(),
        }
    }
}

impl Mailbox {
    pub(in crate::storage::maintenance::collection::scheduler) fn lock(
        &self,
    ) -> MutexGuard<'_, Control> {
        self.control
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }
}
