use crate::storage::maintenance::inspection::validation::Span;

mod next;
mod open;
mod order;
mod record;
mod window;

// Store logical progress over the borrowed manifest. Each read owns a charged
// positional window and repeats the previous one-token lookahead at its offset.
pub(in crate::storage::maintenance::legacy::association) struct ManifestCursor {
    end: u64,
    pub(in crate::storage::maintenance::legacy::association) previous: Option<Span>,
    pub(in crate::storage::maintenance::legacy::association) next_offset: u64,
    done: bool,
}
