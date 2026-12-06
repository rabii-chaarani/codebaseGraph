use super::Scope;
use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind, FixedControlScratch,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;
use std::path::Path;

pub(super) struct State<'a> {
    pub(super) scope: Scope<'a>,
    pub(super) file: File,
    pub(super) owner_path: &'a Path,
}

impl<'a> Scope<'a> {
    pub(super) fn open(
        self,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<State<'a>, FixedControlError> {
        grant.take_entries(4)?;
        let file = open_fixed_control(&self.paths[1], Kind::File, true, scratch)?;
        Ok(State {
            owner_path: &self.paths[2],
            scope: self,
            file,
        })
    }
}
