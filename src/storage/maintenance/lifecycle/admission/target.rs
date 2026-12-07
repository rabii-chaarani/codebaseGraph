mod observe;

pub(crate) use observe::observe_maintenance_binding;

mod duplicate;
mod prepare;
mod recheck;

pub(crate) use prepare::prepare_target_binding;

use super::{BoundConfiguration, Entry, FixedControlScratch, MemoryReservation};

/// Exact-incarnation confirmation witness. Retained non-authority descriptors
/// prevent root/control inode ABA even for legacy roots lacking a nonce. This
/// is preparation, never a lock or enrollment/deletion capability.
pub(crate) struct PreparedTargetBinding {
    digest: [u8; 32],
    root: Entry,
    _root_file: std::fs::File,
    coordination: Entry,
    _coordination_file: Option<std::fs::File>,
    binding: BoundConfiguration,
    repository: Entry,
    state: Entry,
    _repository_file: std::fs::File,
    _state_file: std::fs::File,
    scratch: FixedControlScratch,
    legacy: bool,
    _floor: MemoryReservation,
}
