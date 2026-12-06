use crate::storage::locks::RootedDirectory;

use super::super::record::spec::RemovalSpec;

pub(super) struct Subject<'a> {
    pub(super) spec: &'a RemovalSpec,
    pub(super) present: u16,
    pub(super) parent: &'a RootedDirectory,
    pub(super) root: Option<&'a RootedDirectory>,
}

impl Subject<'_> {
    pub(super) fn name(&self) -> &[u8] {
        &self.spec.name[..usize::from(self.spec.name_len)]
    }
}
