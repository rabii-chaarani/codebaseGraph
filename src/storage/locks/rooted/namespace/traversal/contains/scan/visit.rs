use super::ScopeScan;
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::io;

impl ScopeScan {
    pub(in crate::storage::locks::rooted::namespace::traversal::contains) fn visit(
        &mut self,
        allowed: Option<&[u8]>,
        name: &[u8],
        grant: &mut MutationGrant,
    ) -> io::Result<()> {
        if let Err(error) = grant.take_entry() {
            *self = Self::Exhausted(error);
            return Err(io::ErrorKind::Interrupted.into());
        }
        if matches!(self, Self::Empty) && allowed == Some(name) {
            *self = Self::Found;
            return Ok(());
        }
        *self = Self::Extra;
        Err(io::ErrorKind::Interrupted.into())
    }
}
