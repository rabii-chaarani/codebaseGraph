//! Administrative legacy quiescence. Control coverage is independent of payload
//! origin. Only actual current OS exclusion plus a bound operator confirmation
//! can enroll an old scope; observations and serialized versions grant nothing.
use super::locks::{FixedControlError, FixedControlProblem as Problem};

mod addresses;
mod binding;
mod capsule;
mod disk;
mod mutation;
mod observation;
mod phase;
mod prepared;
mod reactivate;
mod record;
mod scope_kind;
mod slots;
mod source_file;
mod usage;
mod wire;

pub(super) use addresses::*;
pub(super) use binding::{image::BINDING_BYTES, Binding};
pub(super) use capsule::*;
pub(super) use disk::*;
pub(super) use mutation::{write_range, PreparedSourcePublication};
pub(super) use observation::{observe_files, observe_files_named, Observation};
pub(crate) use phase::LegacyPhase;
pub(super) use prepared::*;
pub(crate) use reactivate::reactivate_legacy_source;
pub(super) use record::Record;
pub(crate) use scope_kind::LegacyScopeKind;
pub(crate) use usage::*;
pub(super) use wire::{checked, checksum, component, id, read_id};

pub(super) fn invalid(p: Problem) -> FixedControlError {
    FixedControlError::Invalid(p)
}
#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "maintenance_legacy_guard/tests/source_observation_layout_tests.rs"]
mod source_observation_layout_tests;
