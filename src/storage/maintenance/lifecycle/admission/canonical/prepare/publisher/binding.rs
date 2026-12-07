use crate::storage::maintenance::lifecycle::admission::{
    open_fixed_control, AdmissionError, Entry, Kind, Path,
};

use super::super::resources::Resources;
use std::fs::File;
mod wire;

use crate::storage::maintenance::lifecycle::controls::PublisherBinding;

pub(super) fn read(
    root: &Path,
    resources: &mut Resources,
) -> Result<(Entry, File, PublisherBinding), AdmissionError> {
    let scratch = &mut resources.scratch;
    let entry = Entry::prepare(
        root.join(".publication.binding"),
        Kind::File,
        false,
        scratch,
    )?;
    let mut file = open_fixed_control(&entry.path, Kind::File, false, scratch)?;
    let publisher = wire::decode(&mut file, &entry.stamp.unwrap(), &mut resources.read)?;
    Ok((entry, file, publisher))
}
