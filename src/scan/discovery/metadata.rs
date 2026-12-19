use super::{Files, NativeError, Path, ProfileSet, SourceSelection, SourceSnapshot};
use crate::hash;
use std::{fs, io};

#[cfg(test)]
pub(in crate::scan) fn snapshot(
    path: &Path,
    relative: String,
    language: Option<String>,
) -> Result<SourceSnapshot, NativeError> {
    read_snapshot(path, relative, language, None)
}

fn read_snapshot(
    path: &Path,
    relative: String,
    language: Option<String>,
    probe: Option<&dyn Fn() -> bool>,
) -> Result<SourceSnapshot, NativeError> {
    let (content_hash, byte_len) = if language.is_some() {
        let map_error = |error| source_error(error, &relative);
        let digest = match probe {
            Some(cancelled) => probe::digest(path, cancelled),
            None => hash::sha256_file(path),
        }
        .map_err(map_error)?;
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
mod probe;
mod record;

fn source_error(error: io::Error, relative: &str) -> NativeError {
    match error.kind() {
        io::ErrorKind::NotFound => NativeError::SourceChanged {
            path: relative.to_owned(),
        },
        _ => NativeError::Io(error),
    }
}
