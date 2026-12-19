use super::{
    BTreeMap, BTreeSet, NativeError, NativeSyntaxMaterializationRequest, ProfileSet, SourceSnapshot,
};
use crate::source_selection::SourceSelection;
use std::path::Path;
mod walk;

mod metadata;
#[cfg(test)]
pub(super) use metadata::snapshot;

#[derive(Default)]
pub(super) struct Files {
    pub(super) snapshots: BTreeMap<String, SourceSnapshot>,
    pub(super) supported: BTreeMap<String, SourceSnapshot>,
    pub(super) diagnostics: Vec<String>,
}

pub(super) fn collect(
    request: &NativeSyntaxMaterializationRequest,
    profiles: &ProfileSet,
    cancelled: &impl Fn() -> bool,
) -> Result<Files, NativeError> {
    let root = Path::new(&request.source_root);
    let excluded = request
        .excluded_parts
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let selection = SourceSelection::new(
        &excluded,
        &request.include_patterns,
        &request.exclude_patterns,
        &request.ignore_patterns,
    );
    walk::collect(root, &selection, profiles, cancelled)
}
