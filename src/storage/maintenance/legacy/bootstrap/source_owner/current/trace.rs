use super::super::super::LegacySourceOwner;
use crate::storage::locks::FixedControlError;

pub(super) fn current(owner: &LegacySourceOwner, result: &Result<(), FixedControlError>) {
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        if let Err(error) = result {
            eprintln!(
                "legacy source owner validation failed at {}: {error:?}",
                owner.state_path.display()
            );
        }
    }
}
