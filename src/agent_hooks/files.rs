use super::*;
pub(super) fn load_json(path: &Path) -> Result<Value, String> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(|error| {
            format!(
                "failed to parse agent hook config {}: {error}",
                path.display()
            )
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(error) => Err(format!(
            "failed to read agent hook config {}: {error}",
            path.display()
        )),
    }
}

pub(super) fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    write_json_atomically(path, value).map_err(|error| {
        format!(
            "failed to write agent hook config {}: {error}",
            path.display()
        )
    })
}
