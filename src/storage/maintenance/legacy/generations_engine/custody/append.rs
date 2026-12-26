use super::prefix::CustodyPrefix;
use crate::storage::maintenance::collection::budget::ReservedBytes;
use crate::storage::maintenance::legacy::stream::LegacyStreamHeader;

mod prepare;
mod step;
mod work;

pub(super) use work::work;

/// Keep the charged payload and its validated source prefix together until
/// the caller has reserved the work item that will publish the append.
pub(in super::super) struct PreparedAppend<'a> {
    payload: ReservedBytes,
    _prefix: CustodyPrefix<'a>,
    original: LegacyStreamHeader,
}
