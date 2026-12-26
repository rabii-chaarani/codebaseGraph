use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::generations::publication::scope::Publisher;

use super::successor::Successor;

mod create;
mod existing;

pub(super) fn ensure(
    directory: &RootedDirectory,
    managed: FileIdentity,
    generation: ([u8; 128], u8),
    publisher: Publisher<'_>,
) -> Result<Successor, NativeError> {
    match existing::observe(directory, managed, generation, publisher)? {
        Some(successor) => Ok(successor),
        None => create::write(directory, managed, generation, publisher),
    }
}
