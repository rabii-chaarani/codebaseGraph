use super::{FixedControlError, LeafAction};
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::LegacyEnrollmentAuthority;
use crate::storage::maintenance::legacy::generations_engine::{
    check_current_facts, lease, LegacyNativeScope,
};

mod directory;
mod target;

pub(super) fn apply(
    authority: &LegacyEnrollmentAuthority<'_>,
    action: &mut LeafAction,
    grant: &mut MutationGrant,
    mode: LegacyNativeScope,
    current: Option<FixedFileStamp>,
    same_root: bool,
) -> Result<(), FixedControlError> {
    check_current_facts(mode, current, authority.directory())?;
    let _lease = lease(authority.member_directory(), mode)?;
    target::apply(authority, action, grant, same_root)
}
