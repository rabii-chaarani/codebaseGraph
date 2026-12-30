use super::{
    BTreeMap, ManifestDiff, NativeSyntaxMaterializationResponse, ProgressEvent, SourceSnapshot,
};

impl NativeSyntaxMaterializationResponse {
    pub fn skipped(
        snapshots: BTreeMap<String, SourceSnapshot>,
        diff: ManifestDiff,
        diagnostics: Vec<String>,
        progress_events: Vec<ProgressEvent>,
        phase_timings: BTreeMap<String, f64>,
    ) -> Self {
        Self {
            progress_events,
            skipped: true,
            ..Self::empty(snapshots, diff, diagnostics, phase_timings)
        }
    }

    fn empty(
        snapshots: BTreeMap<String, SourceSnapshot>,
        diff: ManifestDiff,
        diagnostics: Vec<String>,
        phase_timings: BTreeMap<String, f64>,
    ) -> Self {
        Self {
            snapshots,
            diff,
            diagnostics,
            phase_timings,
            ..Self::default()
        }
    }
}
