use crate::storage::maintenance::lifecycle::admission::{
    invalid, AdmissionError, FixedFileStamp, Problem, ReservedBytes,
};

use crate::storage::locks::read_fixed_control;
use crate::storage::maintenance::lifecycle::controls::PublisherBinding;
use std::fs::File;

pub(super) fn decode(
    file: &mut File,
    stamp: &FixedFileStamp,
    read: &mut ReservedBytes,
) -> Result<PublisherBinding, AdmissionError> {
    let length = read_fixed_control(file, stamp, read)?;
    PublisherBinding::decode(&read.as_slice()[..length])
        .map_err(|_| invalid(Problem::InvalidRecord))
}
