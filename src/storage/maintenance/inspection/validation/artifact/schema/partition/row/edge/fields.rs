use super::{indices, ByteSource, NumberKind, Scanner, ValidationIssue};

pub(in crate::storage::maintenance::inspection::validation::artifact::schema::partition::row) fn scan<
    S: ByteSource + ?Sized,
>(
    scanner: &mut Scanner<'_, S>,
    index: usize,
) -> Result<(), ValidationIssue> {
    match index {
        5 => {
            scanner.number(NumberKind::F64, false)?;
        }
        6 => scanner.optional_string()?,
        7..=11 => indices::read(scanner, index)?,
        12 => scanner.metadata()?,
        _ => {
            scanner.string()?;
        }
    }
    Ok(())
}
