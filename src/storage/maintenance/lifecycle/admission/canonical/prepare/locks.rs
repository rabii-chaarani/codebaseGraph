use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, BoundConfiguration, Entry, FixedControlScratch, Path, PathBuf,
};

mod direct;
mod entries;
mod entry;

pub(super) struct Captured {
    pub(super) entries: [Option<Entry>; 10],
    pub(super) count: usize,
}
pub(super) fn capture(
    binding: &BoundConfiguration,
    (writer, root_use): (&Path, &Path),
    worker: PathBuf,
    state: Option<PathBuf>,
    scratch: &mut FixedControlScratch,
) -> Result<Captured, AdmissionError> {
    let mut result = Captured {
        entries: std::array::from_fn(|_| None),
        count: 0,
    };
    result.push(entry::prepare(writer.to_owned(), scratch)?);
    result.push(entry::prepare(root_use.to_owned(), scratch)?);
    result.push(entry::prepare(worker, scratch)?);
    if let Some(path) = state {
        result.push(entry::prepare(path, scratch)?);
    }
    if let Some(pair) = &binding.direct {
        direct::extend(&mut result, pair, scratch)?;
    }
    Ok(result)
}
