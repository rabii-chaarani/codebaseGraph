mod eligibility;
mod mode;
mod record;

use super::{Permission, PreparedLegacyScope, SourceControls};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_guard::Binding;

pub(super) fn publish(
    prepared: &mut PreparedLegacyScope,
    controls: &SourceControls<'_>,
    permission: &Permission<'_>,
    binding: Binding,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let identities = (controls.artifact, controls.member);
    let record = record::initial(prepared, identities, permission);
    let kind = prepared.location.kind;
    let birth = eligibility::authorize(prepared, permission)?;
    mode::verify(kind, permission, &birth.capsule)?;
    birth.publish_created(controls.root, controls.state, binding, record, grant)
}
