use super::{Directories, Guards};
use crate::storage::maintenance_legacy_bootstrap::{LegacyEnrollmentAuthority, LegacySourceOwner};
use crate::storage::maintenance_legacy_guard::LegacyScopeKind;

impl Guards {
    pub(in crate::storage::maintenance_legacy_bootstrap::closed_effect::source) fn authority<'a>(
        &'a self,
        dirs: &'a Directories,
        kind: LegacyScopeKind,
        owner: &LegacySourceOwner,
    ) -> LegacyEnrollmentAuthority<'a> {
        LegacyEnrollmentAuthority {
            kind,
            directory: &dirs.root,
            artifact: &dirs.artifact,
            member: &dirs.member,
            writer: &self.root.writer,
            root_use: &self.member.root_use,
            _family: &self.member.family,
            _native: &self.member.native,
            _gate: &self.root.gate,
            _confirmation: None,
            incarnation: owner.artifact_header[8..40].try_into().unwrap(),
        }
    }
}
