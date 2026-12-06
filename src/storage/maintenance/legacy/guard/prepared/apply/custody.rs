mod locks;

use super::super::{build::headers, PreparedSourceRecovery};
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
    crate::storage::locks::FixedLockedFile, crate::storage::locks::RootedDirectory,
};

pub(super) fn verify(
    plan: &PreparedSourceRecovery,
    root: &RootedDirectory,
    gate: &FixedLockedFile,
    owner: &FixedLockedFile,
) -> Result<(), FixedControlError> {
    let (gate_header, owner_header) = headers::read(gate.file(), owner.file())?;
    let binding = &plan.before.binding;
    if root.identity() != binding.root
        || !locks::match_binding(binding.gate, binding.owner, gate, owner)?
        || gate_header != plan.gate_header
        || owner_header != plan.owner_header
    {
        return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
    }
    Ok(())
}
