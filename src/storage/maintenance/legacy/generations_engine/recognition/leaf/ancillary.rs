use super::{invalid, CleanupMemory, File, FixedControlError, FixedFileStamp, Job};

mod buffer;
mod generation;
mod ready;
mod search;

pub(super) fn verify(
    job: &Job,
    index: u16,
    file: &mut File,
    stamp: FixedFileStamp,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    match index {
        2 => generation::verify(job, buffer::read(file, stamp, memory)?.as_slice()),
        3 => ready::verify(file, stamp),
        // A nonempty WAL or temporary file still needs native recovery.
        4 | 5 if stamp.len() == 0 => Ok(()),
        6 => search::verify(buffer::read(file, stamp, memory)?.as_slice()),
        12 => generation::verify_retirement(buffer::read(file, stamp, memory)?.as_slice()),
        _ => Err(invalid()),
    }
}
