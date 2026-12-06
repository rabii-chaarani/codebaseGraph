use super::{absent, FixedControlError, TerminalBarrierDirectory};
use crate::storage::locks::{FixedControlScratch, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

impl TerminalBarrierDirectory {
    pub(in super::super) fn check(
        &self,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        grant.take_entry()?;
        match self {
            Self::Present { path, identity, .. } => {
                RootedDirectory::open_fixed(path, *identity, false, scratch)?;
            }
            Self::Absent {
                parent,
                identity,
                name,
                name_len,
                ..
            } => {
                let directory = RootedDirectory::open_fixed(parent, *identity, false, scratch)?;
                grant.take_entry()?;
                absent::verify(&directory, &name[..usize::from(*name_len)])?;
            }
        }
        Ok(())
    }
}
