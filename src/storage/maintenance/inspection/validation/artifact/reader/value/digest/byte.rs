use crate::storage::maintenance::inspection::validation::ValidationIssue;

pub(super) fn read(
    mut next: impl FnMut() -> Result<Option<u8>, ValidationIssue>,
) -> Result<u8, ValidationIssue> {
    let mut value = 0;
    for _ in 0..2 {
        let d = next()?.ok_or(ValidationIssue::Schema)?;
        value = value * 16
            + match d {
                b'0'..=b'9' => d - b'0',
                b'a'..=b'f' => d - b'a' + 10,
                _ => return Err(ValidationIssue::Schema),
            };
    }
    Ok(value)
}
