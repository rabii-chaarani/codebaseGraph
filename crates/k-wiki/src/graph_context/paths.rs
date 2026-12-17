use super::*;
pub(super) fn is_safe_relative_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    let has_drive_prefix = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    !path.is_empty()
        && !Path::new(path).is_absolute()
        && !path.starts_with(['/', '\\'])
        && !has_drive_prefix
        && !path.split(['/', '\\']).any(|component| component == "..")
}
