use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::collection::budget::ReservedBytes;
use crate::storage::maintenance::lifecycle::admission::PreparedScopedInvalidation;

use super::super::effects::Effects;
use super::super::subject::Subject;

pub(super) struct Attempt<'a> {
    pub(super) epoch: &'a mut PreparedScopedInvalidation,
    pub(super) observed: &'a [Option<FixedFileStamp>; 16],
    pub(super) visit: &'a mut ReservedBytes,
    pub(super) subject: Subject<'a>,
    pub(super) effects: Effects<'a>,
}
