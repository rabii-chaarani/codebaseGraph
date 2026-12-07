mod key;

use crate::storage::maintenance::inspection::validation::Span;

#[derive(Clone, Copy, Default)]
pub(in crate::storage::maintenance::inspection::validation::join::raw) struct Row {
    pub(in crate::storage::maintenance::inspection::validation::join::raw) occupied: bool,
    pub(in crate::storage::maintenance::inspection::validation::join::raw) domain: u64,
    pub(in crate::storage::maintenance::inspection::validation::join::raw) hash: [u8; 32],
    pub(in crate::storage::maintenance::inspection::validation::join::raw) id: Span,
    pub(in crate::storage::maintenance::inspection::validation::join::raw) raw: u64,
    pub(in crate::storage::maintenance::inspection::validation::join::raw) declared: u64,
    pub(in crate::storage::maintenance::inspection::validation::join::raw) maps: u64,
    pub(in crate::storage::maintenance::inspection::validation::join::raw) ordinal: u64,
    pub(in crate::storage::maintenance::inspection::validation::join::raw) raw_kind: Span,
    pub(in crate::storage::maintenance::inspection::validation::join::raw) map_kind: Span,
}
