use super::{changed, Bytes, FixedControlError, DIGEST_OFFSET};

mod flags;

pub(super) fn require(wire: &Bytes) -> Result<(), FixedControlError> {
    if wire[1113..1120]
        .iter()
        .chain(&wire[1833..1840])
        .chain(&wire[1960..DIGEST_OFFSET])
        .any(|&byte| byte != 0)
    {
        return Err(changed());
    }
    flags::require(wire)
}
