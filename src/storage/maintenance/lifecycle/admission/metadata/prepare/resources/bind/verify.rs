use super::super::super::super::super::{invalid, Problem};
use super::super::PreparedEpoch;
use super::{AdmissionError, RootOriginBinding};

pub(super) fn epoch(
    epoch: &PreparedEpoch,
    origin: &RootOriginBinding,
) -> Result<(), AdmissionError> {
    if epoch.root_facts()
        != (
            origin.root,
            origin.coordination,
            origin.incarnation,
            origin.cohort,
        )
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
