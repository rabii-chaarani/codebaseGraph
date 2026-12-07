use super::super::RetirementLeaf;
use super::{Opened, RootedDirectory};

impl Opened {
    pub(in crate::storage::maintenance::collection::candidate::advance::leaf) fn parent<'a>(
        &'a self,
        root: &'a RootedDirectory,
    ) -> &'a RootedDirectory {
        self.prefix.as_ref().unwrap_or(root)
    }
    pub(in crate::storage::maintenance::collection::candidate::advance::leaf) fn name<'a>(
        &'a self,
        leaf: &'a RetirementLeaf,
    ) -> &'a [u8] {
        if leaf.source_kind == 0 {
            &self.key
        } else {
            &leaf.source_name
        }
    }
}
