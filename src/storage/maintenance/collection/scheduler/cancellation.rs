use crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource;

mod access;

/// Matching queued confirmation evidence available during preparation.
pub(super) type LegacyMetadata = Option<(u64, Option<LegacyConfirmationSource>)>;

pub(crate) struct Cancellation<'a> {
    pub(super) check: &'a dyn Fn() -> bool,
    pub(super) legacy_interest: &'a dyn Fn() -> bool,
    pub(super) legacy_metadata: &'a dyn Fn() -> LegacyMetadata,
}
