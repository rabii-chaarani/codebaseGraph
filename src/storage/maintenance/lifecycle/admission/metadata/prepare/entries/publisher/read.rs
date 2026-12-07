use super::{
    invalid, AdmissionError, Entry, File, FixedControlScratch, Problem, PublisherBinding,
    ReservedBytes,
};
use crate::storage::locks::read_fixed_control;

pub(super) fn binding(
    entry: &Entry,
    read: &mut ReservedBytes,
    scratch: &mut FixedControlScratch,
) -> Result<(PublisherBinding, File), AdmissionError> {
    let mut file = entry.open(scratch, false)?;
    let stamp = entry.stamp.unwrap();
    let len = read_fixed_control(&mut file, &stamp, read)?;
    let publisher = PublisherBinding::decode(&read.as_slice()[..len])
        .map_err(|_| invalid(Problem::InvalidRecord))?;
    Ok((publisher, file))
}
