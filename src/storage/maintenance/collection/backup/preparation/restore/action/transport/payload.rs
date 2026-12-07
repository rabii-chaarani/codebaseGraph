use crate::storage::maintenance::collection::backup::{
    changed, verify_digest, File, FixedControlError, RootedDirectory,
};

use super::{Bound, Request};
use std::io;

pub(super) fn require(
    request: &Request<'_>,
    bound: &Bound,
    file: &File,
    target: &RootedDirectory,
) -> Result<(), FixedControlError> {
    if request.expected.counter() != bound.control.epoch {
        return Err(changed());
    }
    let record = bound.control.record;
    record.payload.recheck(file)?;
    verify_digest(file, record.payload.len(), record.digest, request.cancel)?;
    match target.open_readonly_file(b"partition.json") {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        _ => Err(changed()),
    }
}
