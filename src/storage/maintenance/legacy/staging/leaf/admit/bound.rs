mod identity;

use super::{Error, MutationGrant, PreparedStagingLeaf, StagingLeafMutation};
use crate::storage::maintenance::legacy::bootstrap::LegacyStagingEnrollmentAuthority;

impl PreparedStagingLeaf {
    pub(super) fn with_verified_leaf<R>(
        &self,
        authority: &LegacyStagingEnrollmentAuthority<'_>,
        grant: &mut MutationGrant,
        apply: &mut impl FnMut(&StagingLeafMutation<'_>, &mut MutationGrant) -> Result<R, Error>,
    ) -> Result<R, Error> {
        self.check_authority(authority)?;
        grant.check_time()?;
        let parent = authority.staging_directory();
        let leaf = &self.certificate.row;
        let file = parent.open_readonly_file(&leaf.name[..usize::from(leaf.name_len)])?;
        leaf.stamp.recheck(&file)?;
        grant.check_time()?;
        apply(&StagingLeafMutation { parent, leaf }, grant)
    }
}
