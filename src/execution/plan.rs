use super::timing::elapsed_seconds;
use crate::error::NativeError;
use crate::protocol::{NativeSyntaxMaterializationRequest, NativeSyntaxMaterializationResponse};
use crate::scan;
use std::collections::BTreeMap;
use std::time::Instant;

pub fn plan_materialization(
    request: &NativeSyntaxMaterializationRequest,
) -> Result<NativeSyntaxMaterializationResponse, NativeError> {
    plan(request, scan::scan_sources)
}

pub(crate) fn refresh_plan(
    request: &NativeSyntaxMaterializationRequest,
) -> Result<NativeSyntaxMaterializationResponse, NativeError> {
    plan(request, scan::inspect_sources)
}

fn plan(
    request: &NativeSyntaxMaterializationRequest,
    scan: fn(&NativeSyntaxMaterializationRequest) -> Result<scan::SourceScan, NativeError>,
) -> Result<NativeSyntaxMaterializationResponse, NativeError> {
    let mut phase_timings = BTreeMap::new();
    let scan_started = Instant::now();
    let mut scan = scan(request)?;
    if !request.candidate_paths.is_empty()
        && request
            .previous_manifest
            .as_ref()
            .is_some_and(|manifest| manifest.schema_version >= 2)
    {
        retain_candidates(&mut scan.diff, &request.candidate_paths);
    }
    phase_timings.insert("scan_seconds".to_string(), elapsed_seconds(scan_started));
    Ok(NativeSyntaxMaterializationResponse::skipped(
        scan.snapshots,
        scan.diff,
        scan.diagnostics,
        Vec::new(),
        phase_timings,
    ))
}

fn retain_candidates(diff: &mut crate::protocol::ManifestDiff, paths: &[String]) {
    let candidates = paths
        .iter()
        .map(String::as_str)
        .collect::<std::collections::BTreeSet<_>>();
    diff.added.retain(|path| candidates.contains(path.as_str()));
    diff.modified
        .retain(|path| candidates.contains(path.as_str()));
    diff.deleted
        .retain(|path| candidates.contains(path.as_str()));
}
#[cfg(test)]
#[test]
fn candidates_filter_changes_but_keep_unchanged_paths() {
    let paths = vec!["a".to_string(), "b".to_string()];
    let mut diff = crate::protocol::ManifestDiff {
        added: paths.clone(),
        modified: paths.clone(),
        deleted: paths.clone(),
        unchanged: paths.clone(),
        force_rebuild: true,
    };
    retain_candidates(&mut diff, &paths[1..]);
    assert_eq!(diff.added, ["b"]);
    assert_eq!(diff.modified, ["b"]);
    assert_eq!(diff.deleted, ["b"]);
    assert_eq!(diff.unchanged, paths);
    assert!(diff.force_rebuild);
}
