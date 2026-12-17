use super::*;
impl BundleIndex<'_> {
    pub(super) fn record_timestamp(&mut self, concept: &Concept) {
        if let Some(timestamp) = &concept.timestamp {
            self.change_entries.push(ChangeEntry {
                sort_key: timestamp.clone(),
                date: timestamp.clone(),
                title: concept.display_title().to_owned(),
                summary: concept
                    .description
                    .clone()
                    .unwrap_or_else(|| "Concept timestamp".to_owned()),
                href: None,
            });
        }
    }
    pub(super) fn record_logs(&mut self, bundle: &Bundle) {
        for directory in &bundle.directories {
            for entry in &directory.log_entries {
                self.change_entries.push(ChangeEntry {
                    sort_key: entry.date.clone(),
                    date: entry.date.clone(),
                    title: format!(
                        "{}: {}",
                        entry.category,
                        display_directory_path(&entry.scope_path)
                    ),
                    summary: entry.text.clone(),
                    href: None,
                });
            }
        }
    }
}
