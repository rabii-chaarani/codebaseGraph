use super::{Boundary, LegacyEnrollmentAuthority, LegacyQuiescenceConfirmation};
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;

pub(super) fn borrow<'a>(
    kind: LegacyScopeKind,
    boundary: &'a Boundary,
    source: ([u8; 32], Option<&'a LegacyQuiescenceConfirmation<'a>>),
) -> LegacyEnrollmentAuthority<'a> {
    let (incarnation, confirmation) = source;
    let custody = &boundary.custody;
    let guards = &boundary.guards;
    LegacyEnrollmentAuthority {
        kind,
        directory: &custody.directories.root,
        artifact: &custody.directories.artifact,
        member: &custody.directories.member,
        writer: &custody.write.writer,
        root_use: &guards.root_use,
        _family: &guards.family,
        _native: &guards.native,
        _gate: &custody.write.gate,
        _confirmation: confirmation,
        incarnation,
    }
}
