use super::{CandidateError, RootedDirectory, Selection};

impl Selection<'_> {
    pub(in crate::storage::maintenance::collection::candidate::terminal::select::scan::registry) fn next(
        &mut self,
        root: &RootedDirectory,
    ) -> Result<Option<&[u8]>, CandidateError> {
        let (name, len) = self.choose(root)?;
        self.previous = name;
        self.length = len;
        Ok((len != 0).then_some(&self.previous[..len]))
    }
}
