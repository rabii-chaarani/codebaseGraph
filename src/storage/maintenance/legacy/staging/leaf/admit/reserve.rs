use super::{Error, MutationGrant};
use crate::storage::maintenance::collection::budget::ResourceLimit;

pub(super) fn effects(
    grant: &mut MutationGrant,
    caller_callback_entries: usize,
) -> Result<(), Error> {
    let entries = 2usize
        .checked_add(caller_callback_entries)
        .ok_or(Error::Resource(ResourceLimit::ArithmeticOverflow))?;
    grant.take_entries(entries).map_err(Into::into)
}
