use super::WatchEventFilter;
use notify::Event;
use notify::EventKind;
use std::path::Path;

impl WatchEventFilter {
    pub(in crate::api::refresh) fn directory_rescan_path_count(&self, event: &Event) -> usize {
        if !matches!(
            event.kind,
            EventKind::Remove(_) | EventKind::Modify(notify::event::ModifyKind::Name(_))
        ) {
            return 0;
        }
        event
            .paths
            .iter()
            .filter(|path| self.directory_change_path(path))
            .count()
    }

    pub(in crate::api::refresh) fn directory_change_path(&self, path: &Path) -> bool {
        if self
            .configuration
            .is_configuration_path(path, &self.paths.current_dir)
            || self.paths.is_protected_path(path)
        {
            return false;
        }
        let Some(relative) = self.paths.relative_event_path(path) else {
            return false;
        };
        if relative.as_os_str().is_empty()
            || !self
                .source_selection()
                .should_descend(&relative.to_string_lossy())
        {
            return false;
        }
        path.is_dir() || path.extension().is_none()
    }
}
