use super::*;
pub(super) fn render_bundle_diagnostics(
    bundle: &Bundle,
    derived: &[RenderedDiagnostic],
) -> Vec<RenderedDiagnostic> {
    let mut diagnostics = bundle
        .diagnostics
        .iter()
        .map(render_external_diagnostic)
        .collect::<Vec<_>>();
    diagnostics.extend(derived.iter().cloned());
    diagnostics.sort_by(|left, right| {
        (
            &left.source_path,
            &left.code,
            &left.message,
            &left.anchor,
            left.line,
        )
            .cmp(&(
                &right.source_path,
                &right.code,
                &right.message,
                &right.anchor,
                right.line,
            ))
    });
    diagnostics
}

pub(super) fn render_external_diagnostic(diagnostic: &Diagnostic) -> RenderedDiagnostic {
    RenderedDiagnostic {
        anchor: broken_link_anchor(&diagnostic.source_path, &diagnostic.message),
        severity: diagnostic.severity,
        code: diagnostic.code.clone(),
        source_path: diagnostic.source_path.clone(),
        line: diagnostic.line,
        message: diagnostic.message.clone(),
    }
}
