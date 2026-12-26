use super::*;
impl LocalWikiService {
    pub(super) fn compile_loaded(
        loaded: &[LoadedBundle],
        generated_at: &str,
        source_revision: Option<String>,
    ) -> WikiProjection {
        let mut diagnostics = validation_diagnostics(loaded);
        let origins = origins(loaded);
        let request = CompileRequest {
            generated_at: generated_at.to_string(),
            source_revision,
            bundles: loaded.iter().cloned().map(source_bundle).collect(),
        };
        let mut projection = compile_projection(request);
        for bundle in &mut projection.bundles {
            adjust_lines(bundle, &origins);
            bundle
                .diagnostics
                .extend(diagnostics.remove(&bundle.id).unwrap_or_default());
            bundle.normalize();
            bundle.diagnostics.dedup();
        }
        projection
    }
}
fn validation_diagnostics(
    loaded: &[LoadedBundle],
) -> BTreeMap<String, Vec<crate::diagnostic::Diagnostic>> {
    loaded
        .iter()
        .map(|bundle| {
            (
                bundle.id.clone(),
                validate_bundle(bundle, ConformanceProfile::Consume).diagnostics,
            )
        })
        .collect::<BTreeMap<_, _>>()
}
