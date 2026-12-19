use super::*;
impl Files {
    pub(in crate::scan::discovery) fn record(
        &mut self,
        path: &Path,
        relative: String,
        selection: &SourceSelection<'_>,
        profiles: &ProfileSet,
        probe: Option<&dyn Fn() -> bool>,
    ) -> Result<(), NativeError> {
        if !selection.includes_file(&relative) {
            if probe.is_none() {
                self.diagnostics.push(format!("Ignored file: {relative}"));
            }
            return Ok(());
        }
        let snapshot = read_snapshot(
            path,
            relative.clone(),
            profiles.language_for_path(path),
            probe,
        )?;
        self.retain_snapshot(relative, snapshot, probe.is_some());
        Ok(())
    }

    fn retain_snapshot(&mut self, relative: String, snapshot: SourceSnapshot, probing: bool) {
        if probing {
            if snapshot.language.is_some() {
                self.supported.insert(relative, snapshot);
            }
            return;
        }
        if snapshot.language.is_some() {
            self.supported.insert(relative.clone(), snapshot.clone());
        } else {
            self.diagnostics
                .push(format!("Skipped unsupported file: {relative}"));
        }
        self.snapshots.insert(relative, snapshot);
    }
}
