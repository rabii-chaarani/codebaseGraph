mod access;
pub(super) mod custody;

use custody::Custody;

pub(crate) struct LegacyCompletionAuthority<'a> {
    pub(super) custody: &'a Custody<'a>,
}
