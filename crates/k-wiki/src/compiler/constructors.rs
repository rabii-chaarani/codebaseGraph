use super::*;
impl CompileRequest {
    pub fn new(generated_at: impl Into<String>, source_revision: Option<String>) -> Self {
        Self {
            generated_at: generated_at.into(),
            source_revision,
            bundles: Vec::new(),
        }
    }
}

impl SourceDocument {
    pub fn concept(
        path: impl Into<String>,
        concept_type: impl Into<String>,
        body_markdown: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            kind: SourceDocumentKind::Concept,
            concept_type: Some(concept_type.into()),
            body_markdown: body_markdown.into(),
            ..Self::default()
        }
    }

    pub fn index(path: impl Into<String>, body_markdown: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            kind: SourceDocumentKind::Index,
            body_markdown: body_markdown.into(),
            ..Self::default()
        }
    }

    pub fn log(path: impl Into<String>, body_markdown: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            kind: SourceDocumentKind::Log,
            body_markdown: body_markdown.into(),
            ..Self::default()
        }
    }
}
