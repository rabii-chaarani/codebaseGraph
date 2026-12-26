use super::{invalid, AdmissionError, MutationGrant, Problem};
use std::fs::File;

pub(super) fn verified(stream: &File, grant: &mut MutationGrant) -> Result<(), AdmissionError> {
    grant.check_time()?;
    stream.set_len(0)?;
    grant.check_time()?;
    stream.sync_all()?;
    grant.check_time()?;
    if stream.metadata()?.len() != 0 {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
