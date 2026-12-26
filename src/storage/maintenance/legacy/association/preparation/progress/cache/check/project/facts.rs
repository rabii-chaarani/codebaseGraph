use crate::storage::maintenance::legacy::association::{LegacyProjectedFact, Span};

mod complete;
mod row;

pub(super) struct Facts {
    selected: [LegacyProjectedFact; 5],
    count: usize,
}
impl Facts {
    pub(super) fn new() -> Self {
        Self {
            selected: [LegacyProjectedFact {
                domain: 0,
                ordinal: 0,
                fields: [Span::default(); 5],
            }; 5],
            count: 0,
        }
    }
}
