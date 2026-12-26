use super::*;
impl Draft {
    pub(super) fn add(&mut self, bundle: &mut Bundle, document: SourceDocument) {
        let path = normalize_source_path(&document.path);
        match document.kind {
            SourceDocumentKind::Concept => self.concept(bundle, document, path),
            SourceDocumentKind::Index => {
                let directory_path = reserved_document_directory(&path);
                ensure_directory_chain(&directory_path, &mut self.directories);
                let entry = self.directories.entry(directory_path).or_default();
                entry.index_source = IndexSource::Authored;
                entry.title = document.title;
                entry.description = document.description;
                entry.body_markdown = document.body_markdown;
            }
            SourceDocumentKind::Log => {
                let scope_path = reserved_document_directory(&path);
                ensure_directory_chain(&scope_path, &mut self.directories);
                self.logs.push(LogSource {
                    scope_path,
                    source_path: path,
                    body_markdown: document.body_markdown,
                });
            }
        }
    }
}
