use super::{ByteSource, Scanner, ValidationIssue};

pub(super) fn scan<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    index: usize,
) -> Result<(), ValidationIssue> {
    match index {
        0 => scanner.facts.path = scanner.string()?,
        3 => scanner.facts.partition_id = scanner.string()?,
        4 => {
            if scanner.hex_string()? != scanner.facts.key {
                return Err(ValidationIssue::Schema);
            }
        }
        _ => unreachable!(),
    }
    Ok(())
}
