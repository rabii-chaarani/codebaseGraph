mod observe;

use std::fs::File;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::references::ManifestReferenceContext,
    crate::storage::maintenance::collection::references::ReferenceIssue,
};

pub(crate) type ManifestVisitor<'a> =
    dyn FnMut(&File, ManifestReferenceContext) -> Result<(), ReferenceIssue> + 'a;

pub(in crate::storage::maintenance::collection::references) struct Inputs<'a, 'visitor> {
    pub(in crate::storage::maintenance::collection::references) key: [u8; 32],
    pub(in crate::storage::maintenance::collection::references) memory: &'a CleanupMemory,
    pub(in crate::storage::maintenance::collection::references) cancel: &'a dyn Fn() -> bool,
    pub(in crate::storage::maintenance::collection::references) visit:
        &'a mut ManifestVisitor<'visitor>,
}
