//! Administrative legacy quiescence. Control coverage is independent of payload
//! origin. Only actual current OS exclusion plus a bound operator confirmation
//! can enroll an old scope; observations and serialized versions grant nothing.
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem as Problem,
};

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
pub(super) mod scratch;
mod slots;
mod source_file;
mod usage;
mod wire;

pub(in crate::storage) use addresses::*;
pub(in crate::storage) use binding::{image::BINDING_BYTES, Binding};
pub(in crate::storage) use capsule::*;
pub(in crate::storage) use disk::*;
pub(in crate::storage) use mutation::{write_range, PreparedSourcePublication};
pub(in crate::storage) use observation::{observe_files, observe_files_named, Observation};
pub(crate) use phase::LegacyPhase;
pub(in crate::storage) use prepared::*;
pub(crate) use reactivate::reactivate_legacy_source;
pub(in crate::storage) use record::Record;
pub(crate) use scope_kind::LegacyScopeKind;
pub(crate) use usage::*;
pub(in crate::storage) use wire::{checked, checksum, component, id, read_id};

pub(in crate::storage) fn invalid(p: Problem) -> FixedControlError {
    FixedControlError::Invalid(p)
}
#[cfg(test)]
pub(super) mod tests;

#[cfg(test)]
#[path = "guard/tests/source_observation_layout_tests.rs"]
mod source_observation_layout_tests;
