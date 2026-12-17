use std::{io::Read, path::Path};
mod comment;
pub(super) fn validate_pax_global_metadata<R: Read>(
    entry: &mut tar::Entry<R>,
) -> Result<(), String> {
    let path = entry
        .path()
        .map_err(|error| format!("invalid PAX global header path: {error}"))?;
    if path != Path::new("pax_global_header") {
        return Err(format!(
            "unexpected PAX global header path: {}",
            path.display()
        ));
    }
    comments(entry)
}

fn comments<R: Read>(entry: &mut tar::Entry<R>) -> Result<(), String> {
    let mut extensions = entry
        .pax_extensions()
        .map_err(|error| format!("invalid PAX global metadata: {error}"))?
        .ok_or_else(|| "PAX global header has no metadata".to_string())?;
    let mut count = 0;
    for extension in &mut extensions {
        let extension =
            extension.map_err(|error| format!("invalid PAX global metadata: {error}"))?;
        comment::validate(extension)?;
        count += 1;
    }
    if count != 1 {
        return Err(format!(
            "expected one OpenSSL source PAX comment, found {count}"
        ));
    }
    Ok(())
}
