use super::*;
use crate::storage::locks::{path_identity, RootedDirectory};

pub(super) struct Inputs {
    pub(super) root: RootedDirectory,
    pub(super) names: Vec<Vec<u8>>,
}

pub(super) fn prepare(
    runs: &[RunDescriptor],
    final_stream: bool,
) -> Result<Option<Inputs>, NativeError> {
    let Some(first) = runs.first().filter(|_| final_stream) else {
        return Ok(None);
    };
    let parent = first
        .path
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    let root = RootedDirectory::open(parent, path_identity(parent)?)?;
    let names = runs
        .iter()
        .map(|run| name(&run.path, parent))
        .collect::<io::Result<_>>()?;
    Ok(Some(Inputs { root, names }))
}
pub(super) fn open(
    inputs: Option<&Inputs>,
    descriptor: &RunDescriptor,
    index: usize,
) -> Result<RunReader, NativeError> {
    let Some(inputs) = inputs else {
        return RunReader::open(&descriptor.path);
    };
    let file = inputs.root.open_readonly_file(&inputs.names[index])?;
    Ok(RunReader {
        reader: BufReader::new(file),
    })
}
fn name(path: &Path, parent: &Path) -> io::Result<Vec<u8>> {
    path.file_name()
        .filter(|_| path.parent() == Some(parent))
        .map(|name| name.as_encoded_bytes().to_vec())
        .ok_or_else(|| io::ErrorKind::InvalidInput.into())
}
