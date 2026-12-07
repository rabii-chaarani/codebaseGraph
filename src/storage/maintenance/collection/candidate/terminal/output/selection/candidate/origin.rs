use super::super::super::receipt::decode;
use crate::storage::locks::read_fixed_range;
use crate::storage::locks::{FixedControlKind, FixedFileStamp};
use crate::storage::maintenance::collection::candidate::terminal::output::selection::Search;
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;
use std::fs::File;

impl Search<'_, '_> {
    pub(super) fn read_origin(&self, name: &[u8]) -> Option<(File, WorkspaceOriginFacts)> {
        let file = self.context.registry.open_readonly_file(name).ok()?;
        let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).ok()?;
        let mut bytes = [0; 1024];
        read_fixed_range(&file, 0, &mut bytes).ok()?;
        let fact = decode(&bytes, stamp.identity(), None, self.context.memory).ok()?;
        Some((file, fact))
    }
}
