use super::fields::Fields;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::inspection::validation::ByteSource;
use crate::storage::maintenance::legacy::association::cache::projection::Binding;
use crate::storage::maintenance::legacy::association::ManifestRecord;

pub(in super::super) struct Scope<'a> {
    pub(in super::super) binding: &'a Binding<'a>,
    pub(in super::super) edge: bool,
    pub(in super::super) record: ManifestRecord,
}

pub(super) struct Facts<'a> {
    pub(super) bytes: &'a dyn ByteSource,
    pub(super) memory: &'a CleanupMemory,
    pub(super) fields: Fields,
    pub(super) scope: &'a Scope<'a>,
}
