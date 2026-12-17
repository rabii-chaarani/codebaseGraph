use super::{BTreeMap, ManifestDiff, NativeSyntaxMaterializationRequest, SourceSnapshot};
use crate::protocol::NativeManifest;

mod compatibility;
pub(super) use compatibility::requires_full_source_rebuild;

pub(super) fn compute_diff(
    request: &NativeSyntaxMaterializationRequest,
    supported: &BTreeMap<String, SourceSnapshot>,
    full_rebuild: bool,
) -> ManifestDiff {
    let previous = request.previous_manifest.as_ref();
    let mut diff = ManifestDiff {
        added: Vec::new(),
        modified: Vec::new(),
        unchanged: Vec::new(),
        deleted: Vec::new(),
        force_rebuild: true,
    };
    if let Some(previous) = previous {
        diff.deleted = previous
            .files
            .keys()
            .filter(|path| !supported.contains_key(*path))
            .cloned()
            .collect();
        if !full_rebuild && compatibility::can_reuse(previous, request) {
            diff.force_rebuild = false;
            classify(previous, supported, &mut diff);
            return diff;
        }
    }
    diff.added.extend(supported.keys().cloned());
    diff
}

fn classify(
    previous: &NativeManifest,
    supported: &BTreeMap<String, SourceSnapshot>,
    diff: &mut ManifestDiff,
) {
    for (path, snapshot) in supported {
        let paths = match previous.files.get(path) {
            None => &mut diff.added,
            Some(entry)
                if entry.content_hash == snapshot.content_hash
                    && entry.language == snapshot.language.as_deref().unwrap_or_default() =>
            {
                &mut diff.unchanged
            }
            Some(_) => &mut diff.modified,
        };
        paths.push(path.clone());
    }
}
