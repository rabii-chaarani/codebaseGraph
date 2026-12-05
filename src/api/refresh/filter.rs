mod configuration;
mod directory_events;
pub(super) mod event_kind;
pub(super) mod model;
pub(super) mod paths;
mod patterns;
mod selection;

use model::{ConfigurationWatch, WatchPaths, WatchRules};

#[derive(Debug)]
pub(crate) struct WatchEventFilter {
    pub(super) paths: WatchPaths,
    pub(super) configuration: ConfigurationWatch,
    rules: WatchRules,
}
