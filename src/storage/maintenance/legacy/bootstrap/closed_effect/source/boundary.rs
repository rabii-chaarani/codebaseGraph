mod authority;
mod member;
mod root;

use super::super::super::{LegacySourceOwner, PreparedLegacyScope};
use super::directories::Directories;
use crate::storage::locks::{FixedControlError, FixedLockedFile};
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;

pub(super) struct Guards {
    member: member::MemberGuards,
    root: RootGuards,
}

struct RootGuards {
    _state: File,
    gate: FixedLockedFile,
    writer: FixedLockedFile,
}

pub(super) fn lock(
    prepared: &mut PreparedLegacyScope,
    owner: &LegacySourceOwner,
    dirs: &Directories,
    grant: &mut MutationGrant,
) -> Result<Guards, FixedControlError> {
    let root = root::lock(prepared, owner, &dirs.root, grant)?;
    let member = member::lock(prepared, owner, dirs, grant)?;
    Ok(Guards { member, root })
}
