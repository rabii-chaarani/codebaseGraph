mod access;

use crate::storage::maintenance::inspection::validation::Span;

pub(super) struct Progress {
    pub(super) next: u64,
    pub(super) rows: u64,
    pub(super) previous: [Span; 3],
}
