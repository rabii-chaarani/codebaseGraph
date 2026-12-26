mod mode;

use super::{Permission, PreparedLegacyScope, SourceControls};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::enrollment::settlement::request::digest;
use crate::storage::maintenance::legacy::guard::invalid;

pub(super) fn promote(
    prepared: &mut PreparedLegacyScope,
    controls: &SourceControls<'_>,
    permission: &Permission<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let expected = digest(prepared);
    let birth = prepared
        .birth
        .as_mut()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    mode::verify(
        &birth.capsule,
        expected,
        permission.cohort.is_some(),
        permission.automatic,
    )?;
    birth.promote(
        controls.root,
        controls.state,
        controls.gate,
        controls.owner,
        grant,
    )
}
