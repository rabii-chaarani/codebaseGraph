// Raw row joins revisit arbitrary offsets. Inflate once per scan into an
// anonymous, handle-owned file. It carries no cache identity or authority.
use super::*;
pub(super) fn inflate(
    mut cursor: Cursor<'_>,
    cancel: &dyn Fn() -> bool,
) -> Result<std::fs::File, ValidationIssue> {
    let mut file = tempfile::tempfile()
        .and_then(super::private::private)
        .map_err(|e| ValidationIssue::Io(e.kind()))?;

    while cursor.advance(cancel)? {
        let n = (cursor.end - cursor.start) as usize;
        file.write_all(&cursor.page.as_slice()[..n])
            .map_err(|e| ValidationIssue::Io(e.kind()))?;
    }
    Ok(file)
}
