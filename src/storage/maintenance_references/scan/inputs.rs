mod observe;

use crate::storage::{
    maintenance_budget::CleanupMemory,
    maintenance_references::{ManifestReferenceContext, ReferenceIssue},
};
use std::fs::File;

pub(crate) type ManifestVisitor<'a> =
    dyn FnMut(&File, ManifestReferenceContext) -> Result<(), ReferenceIssue> + 'a;

pub(in crate::storage::maintenance_references) struct Inputs<'a, 'visitor> {
    pub(in crate::storage::maintenance_references) key: [u8; 32],
    pub(in crate::storage::maintenance_references) memory: &'a CleanupMemory,
    pub(in crate::storage::maintenance_references) cancel: &'a dyn Fn() -> bool,
    pub(in crate::storage::maintenance_references) visit: &'a mut ManifestVisitor<'visitor>,
}
