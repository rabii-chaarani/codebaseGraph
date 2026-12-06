use super::{invalid, Control, FixedControlError, LegacyNativeScope};
use crate::storage::layout::generation::identifier::valid;

pub(super) fn validate(control: &Control) -> Result<(), FixedControlError> {
    let (name, padding) = control.member.split_at(usize::from(control.member_len));
    if padding.iter().any(|byte| *byte != 0)
        || control.mode == LegacyNativeScope::ManagedGeneration && !valid(name)
    {
        return Err(invalid());
    }
    Ok(())
}
