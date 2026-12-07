use crate::storage::maintenance::lifecycle::admission::AdmissionError;
use crate::storage::maintenance::lifecycle::admission::{invalid, Problem};
use crate::storage::maintenance::lifecycle::controls::PublisherBinding;

use crate::storage::locks::FileIdentity;

pub(super) type RootFacts = (FileIdentity, FileIdentity, [u8; 32], FileIdentity);

pub(super) fn require_scope(
    observed: &PublisherBinding,
    (root, coordination, incarnation, _): RootFacts,
) -> Result<(), AdmissionError> {
    if observed.root != root
        || observed.coordination != coordination
        || observed.incarnation != incarnation
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
