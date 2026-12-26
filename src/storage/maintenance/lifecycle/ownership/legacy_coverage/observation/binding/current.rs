use super::super::Problem;
use super::{Error, LedgerState, ReferenceDomain};
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::errors::native;

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::observation) fn verify(
    domain: &ReferenceDomain,
    state: &LedgerState,
) -> Result<(), Error> {
    state.stamp.recheck(&state.file)?;
    if !domain.revalidate().map_err(native)? {
        return Err(Problem::Changed.into());
    }
    Ok(())
}
