use super::{changed, Bytes, FixedControlError};

pub(super) fn require(wire: &Bytes) -> Result<(), FixedControlError> {
    if (wire[1920..1928] == [0; 8] && wire[1928..1960].iter().any(|&byte| byte != 0))
        || wire[1832] > 1
        || (wire[1832] == 0 && wire[1840..1920].iter().any(|&byte| byte != 0))
    {
        return Err(changed());
    }
    Ok(())
}
