mod edge;
mod node;

use super::super::super::StagingPayloadKind;
use crate::storage::maintenance::inspection::validation::NumberKind;

pub(super) enum Field {
    Text(Option<usize>),
    Number(NumberKind, bool),
    Metadata,
}

pub(super) struct Property(pub(super) &'static [u8], pub(super) Field);

pub(super) struct Schema {
    pub(super) fields: &'static [Property],
    pub(super) required: u32,
}

pub(super) fn for_kind(kind: StagingPayloadKind) -> &'static Schema {
    if kind == StagingPayloadKind::Node {
        &node::SCHEMA
    } else {
        &edge::SCHEMA
    }
}
