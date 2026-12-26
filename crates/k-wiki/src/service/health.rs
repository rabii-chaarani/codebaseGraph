use super::*;
impl LocalWikiService {
    pub(super) fn health(&self, _: &HealthRequest) -> OperationResult {
        let current = self.projection();
        let projection_available = self
            .projection
            .lock()
            .map(|projection| projection.is_some())
            .unwrap_or(false);
        Ok(WikiOperationResponse::Health(HealthResponse {
            ok: current.as_ref().is_ok_and(|projection| {
                projection
                    .bundles
                    .iter()
                    .flat_map(|bundle| &bundle.diagnostics)
                    .all(|diagnostic| diagnostic.severity != DiagnosticSeverity::Error)
            }),
            schema_version: WIKI_SCHEMA_VERSION,
            projection_available,
        }))
    }
}
