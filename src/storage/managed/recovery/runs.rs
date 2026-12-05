mod claim;
mod complete;
mod entry;
mod journal;
mod progress;
mod registration;
mod replay;

mod single;

use crate::error::NativeError;

fn is_not_found_error(error: &NativeError) -> bool {
    matches!(error, NativeError::Io(error) if error.kind() == std::io::ErrorKind::NotFound)
}
