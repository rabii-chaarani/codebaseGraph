mod evidence;
mod version;

use super::{controls::SourceControls, facts::Accepted};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_legacy_bootstrap::{
    enrollment::permission::Permission, PreparedLegacyScope,
};
use crate::storage::maintenance_legacy_guard::{invalid, Binding};

pub(super) fn accept(
    prepared: &PreparedLegacyScope,
    controls: &SourceControls<'_>,
    permission: &Permission<'_>,
    binding: Binding,
) -> Result<Accepted, FixedControlError> {
    let observed = prepared
        .observation
        .as_ref()
        .ok_or_else(|| invalid(Problem::Changed))?
        .verify(controls.root, controls.gate, controls.owner, controls.state)?;
    if observed.binding != binding {
        return Err(invalid(Problem::Changed));
    }
    version::verify(prepared, permission, observed)?;
    let identities = (controls.artifact, controls.member);
    evidence::verify(prepared, identities, permission, &observed.record)?;
    Ok(Accepted {
        binding: observed.binding,
        record: observed.record,
        commit: observed.commit,
    })
}
