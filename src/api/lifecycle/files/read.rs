use super::*;
pub(in crate::api::lifecycle) use crate::api::json_file::read_json_file;

pub(in crate::api::lifecycle) fn read_optional_text(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "failed to read MCP client config {}: {error}",
            path.display()
        )),
    }
}
