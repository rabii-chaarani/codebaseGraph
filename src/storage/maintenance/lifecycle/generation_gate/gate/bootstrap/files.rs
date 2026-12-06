use crate::storage::locks::{FileIdentity, RootedDirectory};

mod create;
mod rollback;

pub(super) struct FreshGateFiles<'a> {
    pub(super) root: &'a RootedDirectory,
    pub(super) files: [Option<(&'static [u8], FileIdentity)>; 5],
    pub(super) active: bool,
}
