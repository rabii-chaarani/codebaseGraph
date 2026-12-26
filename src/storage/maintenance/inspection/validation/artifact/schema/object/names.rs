use crate::storage::maintenance::inspection::validation::{
    equals, ByteSource, Span, ValidationIssue,
};

pub(super) fn index<S: ByteSource + ?Sized>(
    source: &S,
    key: Span,
    names: &[&str],
) -> Result<usize, ValidationIssue> {
    for (index, name) in names.iter().enumerate() {
        if equals(source, key, name.as_bytes())? {
            return Ok(index);
        }
    }
    Err(ValidationIssue::Schema)
}
