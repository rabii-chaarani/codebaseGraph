use super::PROFILE_TABLES;
use crate::storage::maintenance::inspection::validation::Span;

#[derive(Clone, Copy)]
pub(super) struct CatalogTableCell {
    pub(super) id: u64,
    pub(super) name: Span,
    pub(super) node: bool,
    pub(super) primary: u32,
    pub(super) generated_string_id: bool,
    pub(super) index: u64,
}

pub(super) struct Tables {
    pub(super) cells: [CatalogTableCell; PROFILE_TABLES],
    pub(super) nodes: u64,
    pub(super) indexes: u64,
}

impl Tables {
    pub(super) fn new() -> Self {
        // Native IDs are checked against their exclusive next_id, leaving
        // u64::MAX available as the unassigned table and index marker.
        let empty = CatalogTableCell {
            id: u64::MAX,
            name: Span::default(),
            node: false,
            primary: u32::MAX,
            generated_string_id: false,
            index: u64::MAX,
        };
        Self {
            cells: [empty; PROFILE_TABLES],
            nodes: 0,
            indexes: 0,
        }
    }
}

impl CatalogTableCell {
    pub(super) fn record_id(&mut self, id: u32, logical: u8, physical: u8) {
        // The generated id is the unique STRING property numbered zero.
        self.generated_string_id = (self.primary, id, logical, physical) == (u32::MAX, 0, 50, 20);
        self.primary = id;
    }
}
