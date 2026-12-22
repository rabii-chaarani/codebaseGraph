use super::Witnesses;
use crate::storage::maintenance::legacy::association::{
    ByteSource, CleanupMemory, KeyEncoding, Span, ValidationIssue, WitnessKey,
};

mod cached;
mod native;

impl Witnesses<'_> {
    pub(super) fn with_key<T>(
        &self,
        key: WitnessKey,
        memory: &CleanupMemory,
        read: impl FnOnce(&dyn ByteSource, Span, KeyEncoding) -> Result<T, ValidationIssue>,
    ) -> Result<T, ValidationIssue> {
        if (self.cancel)() {
            return Err(ValidationIssue::Schema);
        }
        match key {
            WitnessKey::Cache {
                key,
                stamp,
                span,
                logical_len,
            } => cached::read(self, (key, stamp, span, logical_len), memory, read),
            WitnessKey::Native {
                locator,
                span,
                json,
            } => native::read(self, (locator, span, json), memory, read),
        }
    }
}
