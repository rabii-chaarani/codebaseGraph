use super::*;
pub(super) fn source_bundle(bundle: LoadedBundle) -> SourceBundle {
    let documents = bundle.entries.iter().map(document).collect();
    SourceBundle {
        id: bundle.id.clone(),
        root_path: bundle.id,
        okf_version: bundle.okf_version.unwrap_or_else(|| "0.1".to_string()),
        title: bundle
            .title
            .unwrap_or_else(|| "Knowledge Bundle".to_string()),
        source_revision: None,
        documents,
    }
}

pub(super) fn document(entry: &crate::bundle::BundleEntry) -> SourceDocument {
    let frontmatter = entry.frontmatter();
    SourceDocument {
        path: entry.source_path.clone(),
        kind: document_kind(entry.kind),
        title: frontmatter.and_then(|value| value.fields.title.clone()),
        description: frontmatter.and_then(|value| value.fields.description.clone()),
        concept_type: frontmatter.and_then(|value| value.fields.type_name.clone()),
        resource: frontmatter.and_then(|value| value.fields.resource.clone()),
        tags: frontmatter
            .map(|value| value.fields.tags.clone())
            .unwrap_or_default(),
        timestamp: frontmatter.and_then(|value| value.fields.timestamp.clone()),
        extensions: frontmatter
            .map(|value| value.extensions.clone())
            .unwrap_or_default(),
        body_markdown: entry.document.body_markdown.clone(),
    }
}
pub(super) fn document_kind(kind: BundleEntryKind) -> SourceDocumentKind {
    match kind {
        BundleEntryKind::Concept => SourceDocumentKind::Concept,
        BundleEntryKind::Index => SourceDocumentKind::Index,
        BundleEntryKind::Log => SourceDocumentKind::Log,
    }
}
