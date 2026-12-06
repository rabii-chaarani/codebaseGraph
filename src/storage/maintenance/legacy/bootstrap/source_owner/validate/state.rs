use super::super::super::LegacySourceOwner;
use crate::storage::locks::FixedControlError;
use std::fs::File;

pub(super) fn verify(owner: &LegacySourceOwner, state: &File) -> Result<(), FixedControlError> {
    for (name, file) in [("named state", state), ("retained state", &owner.state_pin)] {
        if let Err(error) = owner.state_stamp.recheck(file) {
            #[cfg(test)]
            if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
                use crate::storage::locks::{FixedControlKind as Kind, FixedFileStamp};
                eprintln!(
                    "legacy {name} stamp failed at {}: expected {:?}, actual {:?}: {error:?}",
                    owner.state_path.display(),
                    owner.state_stamp,
                    FixedFileStamp::capture(file, Kind::File)
                );
            }
            let _ = name;
            return Err(error);
        }
    }
    Ok(())
}
