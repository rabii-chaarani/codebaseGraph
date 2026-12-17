use super::*;
pub(super) fn validate_concept(
    entry: &crate::bundle::BundleEntry,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !entry.document.has_frontmatter {
        diagnostics.push(Diagnostic::error(
            "missing_frontmatter",
            entry.source_path.clone(),
            Some(1),
            "concept documents require YAML frontmatter",
        ));
        return;
    }

    check_fields(entry, diagnostics)
}
fn check_fields(entry: &crate::bundle::BundleEntry, diagnostics: &mut Vec<Diagnostic>) {
    let Some(frontmatter) = entry.frontmatter() else {
        return;
    };

    if frontmatter.fields.type_name.is_none() {
        diagnostics.push(Diagnostic::error(
            "missing_type",
            entry.source_path.clone(),
            frontmatter.line_for("type").or(Some(1)),
            "concept frontmatter requires a non-empty 'type' field",
        ));
    }

    if frontmatter.fields.okf_version.is_some() {
        diagnostics.push(Diagnostic::error(
            "invalid_reserved_metadata",
            entry.source_path.clone(),
            frontmatter.line_for("okf_version"),
            "only the bundle-root index.md may declare 'okf_version'",
        ));
    }
}

pub(super) fn validate_index(
    entry: &crate::bundle::BundleEntry,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if entry.is_root_index() {
        return;
    }

    if entry.document.has_frontmatter {
        diagnostics.push(Diagnostic::error(
            "reserved_frontmatter",
            entry.source_path.clone(),
            entry
                .frontmatter()
                .and_then(|frontmatter| frontmatter.first_key_line()),
            "nested index.md files must not declare frontmatter",
        ));
    }
}

pub(super) fn validate_log(entry: &crate::bundle::BundleEntry, diagnostics: &mut Vec<Diagnostic>) {
    if entry.document.has_frontmatter {
        diagnostics.push(Diagnostic::error(
            "reserved_frontmatter",
            entry.source_path.clone(),
            entry
                .frontmatter()
                .and_then(|frontmatter| frontmatter.first_key_line()),
            "log.md files must not declare frontmatter",
        ));
    }
}
