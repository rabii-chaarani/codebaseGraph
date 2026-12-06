use super::{DirectPair, Path};
use std::path::Component;

pub(super) fn in_state(pair: &DirectPair, conventional: &Path) -> bool {
    pair.database.starts_with(conventional)
        && pair.manifest.starts_with(conventional)
        && !pair
            .database
            .components()
            .chain(pair.manifest.components())
            .any(|component| matches!(component, Component::ParentDir))
}
