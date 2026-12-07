use super::{Search, Selection};

impl<'a> Selection<'a> {
    pub(in crate::storage::maintenance::collection::candidate::terminal::select::scan::registry) fn new(
        search: &Search<'a>,
        kind: u8,
        pass: u8,
    ) -> Self {
        Self {
            after: search.after,
            cancel: search.cancel,
            kind,
            pass,
            previous: [0; 255],
            length: 0,
            scratch: [0; 4096],
        }
    }
}
