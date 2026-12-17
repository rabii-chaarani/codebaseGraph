use super::*;
pub(super) fn apply_recommended_guidance(bundle: &LoadedBundle, diagnostics: &mut Vec<Diagnostic>) {
    for entry in &bundle.entries {
        match entry.kind {
            BundleEntryKind::Concept => guidance::concept(entry, diagnostics),
            BundleEntryKind::Index if entry.is_root_index() => root(entry, diagnostics),
            BundleEntryKind::Index | BundleEntryKind::Log => {}
        }
    }

    if bundle.entries.iter().all(|entry| !entry.is_root_index()) {
        diagnostics.push(Diagnostic::warning(
            "recommended_okf_version_missing",
            "index.md",
            Some(1),
            "recommended profile expects bundle-root index.md to declare okf_version",
        ));
    }
}

fn root(entry: &crate::bundle::BundleEntry, diagnostics: &mut Vec<Diagnostic>) {
    let okf_version = match &entry.document.frontmatter_state {
        FrontmatterState::Parsed(frontmatter) => frontmatter.fields.okf_version.clone(),
        FrontmatterState::Absent | FrontmatterState::Invalid => None,
    };
    if okf_version.is_none() {
        diagnostics.push(Diagnostic::warning(
            "recommended_okf_version_missing",
            entry.source_path.clone(),
            Some(1),
            "recommended profile expects bundle-root index.md to declare okf_version",
        ));
    }
}
