use super::{invalid, FixedControlError};

pub(super) fn validate(previous: &[u8], term: &[u8]) -> Result<(), FixedControlError> {
    std::str::from_utf8(term).map_err(|_| invalid())?;
    if previous >= term {
        return Err(invalid());
    }
    Ok(())
}
