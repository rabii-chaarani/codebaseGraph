use super::{request::BackupSource, CleanupMemory, ReferenceDomain, ReferenceEpoch};

pub(super) struct SourceBinding<'a> {
    pub(super) source: &'a BackupSource,
    pub(super) domain: &'a ReferenceDomain,
    pub(super) expected: &'a ReferenceEpoch,
    pub(super) memory: &'a CleanupMemory,
    pub(super) cancel: &'a dyn Fn() -> bool,
}
