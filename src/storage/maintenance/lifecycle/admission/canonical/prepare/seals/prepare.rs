use super::super::{directories, locks, publisher, resources::Resources};
use super::Seals;
use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, BoundConfiguration, PathBuf, PreparedEpoch,
};

pub(in super::super) fn capture(
    epoch: &PreparedEpoch,
    binding: &BoundConfiguration,
    worker: PathBuf,
    state_lock: Option<PathBuf>,
    resources: &mut Resources,
) -> Result<Seals, AdmissionError> {
    let frame = epoch.frame();
    let mut locks = locks::capture(
        binding,
        (frame.paths.writer, frame.paths.root_use),
        worker,
        state_lock,
        &mut resources.scratch,
    )?;
    let destination = directories::destination(frame.paths.destination, &mut resources.scratch)?;
    let publisher = publisher::capture(frame.paths.root, epoch.root_facts(), resources)?;
    let (publisher_binding, origin, _binding_file) = publisher.install(&mut locks);
    Ok(Seals {
        locks,
        destination,
        publisher_binding,
        origin,
        _binding_file,
    })
}
