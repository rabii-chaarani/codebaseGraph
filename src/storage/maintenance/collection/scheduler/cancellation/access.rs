use super::{Cancellation, LegacyMetadata};

impl Cancellation<'_> {
    pub(crate) fn is_cancelled(&self) -> bool {
        (self.check)()
    }
    /// Advisory scheduling interest only; this cannot authorize enrollment.
    pub(crate) fn legacy_confirmation_pending(&self) -> bool {
        (self.legacy_interest)()
    }
    /// Advisory bytes for off-permit preparation. Only the actual claimed
    /// non-Send token can authorize the matching mutation later.
    pub(crate) fn legacy_confirmation_metadata(&self) -> LegacyMetadata {
        (self.legacy_metadata)()
    }
}
