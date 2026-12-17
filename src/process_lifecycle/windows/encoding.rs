use super::*;
pub(super) fn wide(value: &OsStr) -> Result<Vec<u16>, String> {
    let mut value: Vec<_> = value.encode_wide().collect();
    if value.contains(&0) {
        return Err("Windows string contains NUL".into());
    }
    value.push(0);
    Ok(value)
}
/// Microsoft CRT parsing rules applied to UTF-16, preserving unpaired surrogates.
pub(super) fn quote(value: &OsStr) -> Result<Vec<u16>, String> {
    let units: Vec<_> = value.encode_wide().collect();
    windows_argument::quoted_units(units)
}
