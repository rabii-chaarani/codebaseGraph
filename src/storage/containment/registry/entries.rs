use std::io;

pub(super) fn present<T>(result: io::Result<T>) -> Result<Option<T>, String> {
    crate::storage::atomic::missing_as_none(result).map_err(|error| error.to_string())
}
