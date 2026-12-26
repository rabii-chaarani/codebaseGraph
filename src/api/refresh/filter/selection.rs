use super::{event_kind::watch_event_refreshes, WatchEventFilter};
use crate::source_selection::SourceSelection;
use notify::Event;
use std::collections::BTreeSet;
use std::path::Path;

impl WatchEventFilter {
    pub(crate) fn relevant_paths(&self, event: &Event) -> BTreeSet<String> {
        if !watch_event_refreshes(event) {
            return BTreeSet::new();
        }
        event
            .paths
            .iter()
            .filter_map(|path| self.relevant_path(path))
            .collect()
    }

    pub(crate) fn relevant_path(&self, path: &Path) -> Option<String> {
        if self
            .configuration
            .is_configuration_path(path, &self.paths.current_dir)
        {
            return self
                .paths
                .relative_event_path(path)
                .map(|relative| relative.to_string_lossy().replace('\\', "/"));
        }
        if self.paths.is_protected_path(path) {
            return None;
        }
        let relative = self.paths.relative_event_path(path)?;
        if relative.as_os_str().is_empty() {
            return None;
        }
        let relative = relative.to_string_lossy().replace('\\', "/");
        if !self.source_selection().includes_file(&relative)
            || self
                .rules
                .profiles
                .language_for_path(Path::new(&relative))
                .is_none()
        {
            None
        } else {
            Some(relative)
        }
    }

    pub(in crate::api::refresh) fn source_selection(&self) -> SourceSelection<'_> {
        SourceSelection::new(
            &self.rules.excluded_parts,
            &self.rules.include_patterns,
            &self.rules.exclude_patterns,
            &self.rules.ignore_patterns,
        )
    }
}
