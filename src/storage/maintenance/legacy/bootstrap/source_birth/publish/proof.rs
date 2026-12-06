use crate::storage::locks::{FileIdentity, FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::Record,
    crate::storage::maintenance::legacy::guard::SourceCreationCapsule,
};

pub(super) fn verify(
    capsule: &SourceCreationCapsule,
    mut template: Binding,
    mut permission: Record,
) -> Result<(), FixedControlError> {
    let zero = FileIdentity::from_fixed_words(0, 0);
    template.gate = zero;
    template.owner = zero;
    template.state = zero;
    template.nonce = permission.job;
    template.owner_nonce = capsule.template.owner_nonce;
    permission.root_use = zero;
    if template != capsule.template || permission != capsule.permission {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
