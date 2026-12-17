use super::*;
pub(super) fn validate_logical_segment(segment: &str) -> Result<(), RenderError> {
    if segment.is_empty() || segment == "." || segment == ".." {
        return Err(RenderError::new(format!(
            "route segment is not allowed: {segment}"
        )));
    }
    if segment.contains('/') || segment.contains('\\') {
        return Err(RenderError::new(format!(
            "route segment contains a path separator: {segment}"
        )));
    }
    if segment.chars().any(|character| character.is_control()) {
        return Err(RenderError::new(format!(
            "route segment contains control characters: {segment}"
        )));
    }
    Ok(())
}
