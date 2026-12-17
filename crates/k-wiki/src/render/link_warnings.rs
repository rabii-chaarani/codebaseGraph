use super::*;
impl BundleIndex<'_> {
    pub(super) fn record_links(&mut self, concept: &Concept) {
        for link in &concept.outbound_links {
            if matches!(link.status, LinkStatus::Broken | LinkStatus::Rejected) {
                let code = if link.status == LinkStatus::Broken {
                    "broken_link"
                } else {
                    "rejected_link"
                };
                self.derived_diagnostics.push(RenderedDiagnostic {
                    anchor: broken_link_anchor(&concept.id, &link.raw_href),
                    severity: DiagnosticSeverity::Warning,
                    code: code.to_owned(),
                    source_path: concept.source_path.clone(),
                    line: None,
                    message: format!(
                        "{} from {}: {}",
                        diagnostic_label(link.status),
                        concept.id,
                        link.raw_href
                    ),
                });
            }
        }
    }
}
