use super::*;

pub(super) fn sort_unique<T: Ord>(values: &mut Vec<T>) {
    values.sort();
    values.dedup();
}
impl WikiProjection {
    pub fn new(generated_at: impl Into<String>, source_revision: Option<String>) -> Self {
        Self {
            schema_version: WIKI_SCHEMA_VERSION,
            generated_at: generated_at.into(),
            source_revision,
            bundles: Vec::new(),
        }
    }

    pub fn normalize(&mut self) {
        self.bundles.sort_by(|left, right| left.id.cmp(&right.id));
        for bundle in &mut self.bundles {
            bundle.normalize();
        }
    }
}

impl Bundle {
    pub fn normalize(&mut self) {
        self.directories
            .sort_by(|left, right| left.path.cmp(&right.path));
        self.concepts.sort_by(|left, right| left.id.cmp(&right.id));
        self.diagnostics.sort_by(|left, right| {
            (
                &left.source_path,
                left.line,
                &left.code,
                &left.severity,
                &left.message,
            )
                .cmp(&(
                    &right.source_path,
                    right.line,
                    &right.code,
                    &right.severity,
                    &right.message,
                ))
        });
        for directory in &mut self.directories {
            directory.normalize();
        }
        for concept in &mut self.concepts {
            concept.normalize();
        }
    }
}

impl Directory {
    pub fn normalize(&mut self) {
        sort_unique(&mut self.child_directories);
        sort_unique(&mut self.concept_ids);
        self.log_entries.sort_by(|left, right| {
            (&right.date, &left.scope_path, &left.category, &left.text).cmp(&(
                &left.date,
                &right.scope_path,
                &right.category,
                &right.text,
            ))
        });
    }
}

impl Concept {
    pub fn normalize(&mut self) {
        sort_unique(&mut self.tags);
        self.headings
            .sort_by(|left, right| (&left.id, left.level).cmp(&(&right.id, right.level)));
        sort_unique(&mut self.outbound_links);
        sort_unique(&mut self.backlinks);
        self.citations.sort_by_key(|citation| citation.number);
    }

    pub fn display_title(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.id)
    }
}
