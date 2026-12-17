use super::*;
/// Win32 creation APIs need the extended prefix for paths beyond MAX_PATH.
/// Make ordinary paths absolute before adding it, preserving UTF-16 losslessly.
pub(super) fn filesystem_path(path: &Path) -> Result<Vec<u16>, String> {
    let absolute = std::path::absolute(path).map_err(err)?;
    let mut units: Vec<_> = absolute.as_os_str().encode_wide().collect();
    let prefix: Vec<_> = "\\\\?\\".encode_utf16().collect();
    if !units.starts_with(&prefix) {
        for unit in &mut units {
            if *unit == b'/' as u16 {
                *unit = b'\\' as u16;
            }
        }
        let mut extended = prefix;
        if units.starts_with(&[92, 92]) {
            extended.extend("UNC\\".encode_utf16());
            extended.extend_from_slice(&units[2..]);
        } else {
            extended.extend(units);
        }
        units = extended;
    }
    if units.contains(&0) {
        return Err("Windows path contains NUL".into());
    }
    units.push(0);
    Ok(units)
}
