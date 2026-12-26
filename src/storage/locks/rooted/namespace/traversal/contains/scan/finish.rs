use super::ScopeScan;
use crate::storage::locks::FixedControlError;
use std::io;

impl ScopeScan {
    pub(in crate::storage::locks::rooted::namespace::traversal::contains) fn finish(
        self,
        result: io::Result<()>,
    ) -> Result<bool, FixedControlError> {
        match self {
            Self::Exhausted(error) => Err(error.into()),
            Self::Extra => Ok(false),
            Self::Empty | Self::Found => result.map(|()| true).map_err(Into::into),
        }
    }
}
