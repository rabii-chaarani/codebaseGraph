use super::{Files, NativeError, Path, ProfileSet, SourceSelection, SourceSnapshot};
use crate::hash;
use std::{fs, io};

pub(in crate::scan) fn snapshot(
    path: &Path,
    relative: String,
    language: Option<String>,
) -> Result<SourceSnapshot, NativeError> {
    let (content_hash, byte_len) = if language.is_some() {
        let map_error = |error: io::Error| match error.kind() {
            io::ErrorKind::NotFound => NativeError::SourceChanged {
                path: relative.clone(),
            },
            _ => NativeError::Io(error),
        };
        let digest = hash::sha256_file(path).map_err(map_error)?;
        let length = fs::metadata(path).map_err(map_error)?.len();
        (digest, length)
    } else {
        (String::new(), 0)
    };
    Ok(SourceSnapshot {
        path: relative,
        absolute_path: path.to_string_lossy().into_owned(),
        content_hash,
        language,
        byte_len,
        source: None,
    })
}
impl Files {
    pub(super) fn record(
        &mut self,
        path: &Path,
        relative: String,
        selection: &SourceSelection<'_>,
        profiles: &ProfileSet,
    ) -> Result<(), NativeError> {
        if !selection.includes_file(&relative) {
            self.diagnostics.push(format!("Ignored file: {relative}"));
            return Ok(());
        }
        let snapshot = snapshot(path, relative.clone(), profiles.language_for_path(path))?;
        if snapshot.language.is_some() {
            self.supported.insert(relative.clone(), snapshot.clone());
        } else {
            self.diagnostics
                .push(format!("Skipped unsupported file: {relative}"));
        }
        self.snapshots.insert(relative, snapshot);
        Ok(())
    }
}
