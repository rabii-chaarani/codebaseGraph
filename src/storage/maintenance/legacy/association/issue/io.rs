use super::super::LegacyIssue;
use crate::storage::maintenance::collection::budget::ResourceLimit;
use std::io;

impl From<ResourceLimit> for LegacyIssue {
    fn from(e: ResourceLimit) -> Self {
        Self::Resource(e)
    }
}
impl From<io::Error> for LegacyIssue {
    fn from(e: io::Error) -> Self {
        Self::Io(e.kind())
    }
}
