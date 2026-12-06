use super::super::{edit, publish};
use super::{directory, FixedControlError, LeafAction, LegacyEnrollmentAuthority, MutationGrant};

pub(super) fn apply(
    authority: &LegacyEnrollmentAuthority<'_>,
    action: &mut LeafAction,
    grant: &mut MutationGrant,
    same_root: bool,
) -> Result<(), FixedControlError> {
    let dirs = directory::capture(authority, action)?;
    let removal = edit::Removal {
        stamp: action.control.stamp,
        cache_leaf: dirs.cache_leaf,
        name: &action.name,
        file: action.file.as_ref(),
        parent: dirs.parent(),
        cache: dirs.cache.as_ref(),
        key: &dirs.key,
    };
    let publication = publish::Publication {
        metadata: &mut action.metadata,
        update: &action.update,
        invalidation: action.invalidation.as_deref_mut(),
        root_use: authority.artifact_use_guard(),
        same_root,
    };
    publish::apply(publication, grant, &mut |grant| {
        edit::remove(&removal, grant)
    })
}
