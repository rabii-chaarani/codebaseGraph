use crate::storage::maintenance::collection::backup::{
    CleanupMemory, MaintenanceTarget, ReferenceDomain, ReferenceEpoch,
};

pub(super) struct Request<'a> {
    pub(super) target: &'a MaintenanceTarget,
    pub(super) domain: &'a ReferenceDomain,
    pub(super) expected: &'a ReferenceEpoch,
    pub(super) memory: &'a CleanupMemory,
    pub(super) cancel: &'a dyn Fn() -> bool,
}
