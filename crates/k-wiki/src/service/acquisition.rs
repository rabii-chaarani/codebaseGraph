use super::*;
impl LocalWikiService {
    pub(super) fn ensure_acquired(loaded: &[LoadedBundle]) -> Result<(), WikiApiError> {
        let diagnostics = loaded
            .iter()
            .flat_map(|bundle| &bundle.diagnostics)
            .filter(|diagnostic| {
                matches!(diagnostic.code.as_str(), "io_read_failed" | "invalid_utf8")
            })
            .collect::<Vec<_>>();
        if diagnostics.is_empty() {
            Ok(())
        } else {
            Err(WikiApiError::new(
                "source_unavailable",
                "wiki source could not be read completely",
            )
            .details(serde_json::json!({"diagnostics": diagnostics})))
        }
    }
}
