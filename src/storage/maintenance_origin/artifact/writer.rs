mod append;
mod completion;
mod continuation;
mod creation;
mod publication;

use super::super::super::locks::FileIdentity;
use super::{OriginFacts, OriginPhase};
use std::fs::File;

/// Created exclusively by the retained actual producer publication lease. Its
/// constructor never adopts an existing receipt and its log is at most 2048 bytes.
pub(crate) struct OriginWriter {
    file: File,
    facts: OriginFacts,
    // A failed append may leave a prefix on disk. The writer may carry its
    // birth identity after that failure, but it cannot append another frame.
    usable: bool,
}
/// A consumed creator's continuation, never reconstructed from an observed
/// receipt. It retains no child file handle across a Windows directory move.
pub(crate) struct OriginPublication {
    facts: OriginFacts,
}

impl OriginWriter {
    /// Release the receipt handle before moving a completed key directory.
    pub(crate) fn into_publication(self) -> Option<OriginPublication> {
        (self.usable && self.facts.phase == OriginPhase::Complete)
            .then_some(OriginPublication { facts: self.facts })
    }
    pub(crate) fn receipt_identity(&self) -> FileIdentity {
        self.facts.receipt
    }
}

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;
