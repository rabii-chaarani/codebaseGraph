mod labels;

use super::Work;
use crate::storage::locks::FixedControlError;

pub(super) use labels::operation;

pub(super) fn report(operation: &str, result: &Result<(), FixedControlError>) {
    if let Err(error) = result {
        if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
            eprintln!("cleanup {operation} mutation rejected: {error:?}");
        }
    }
}
