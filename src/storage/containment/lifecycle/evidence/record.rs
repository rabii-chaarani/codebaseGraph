use std::{fs, io, path::Path};

pub(in crate::storage::containment::lifecycle) fn descriptor_bytes(
    path: &Path,
) -> io::Result<Option<Vec<u8>>> {
    match read_if_present(&path.join("ready.json"))? {
        Some(bytes) => Ok(Some(bytes)),
        None => read_if_present(&path.join("proof.json")),
    }
}

fn read_if_present(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
