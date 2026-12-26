mod read;

use super::super::super::super::{
    invalid, AdmissionError, FixedControlScratch, Problem, ReservedBytes, RootOriginBinding,
};
use super::{Entry, File, PublisherBinding};

pub(super) fn verify(
    entry: &Entry,
    origin: &RootOriginBinding,
    read: &mut ReservedBytes,
    scratch: &mut FixedControlScratch,
) -> Result<(PublisherBinding, File), AdmissionError> {
    let stamp = entry.stamp.unwrap();
    if stamp.identity() != origin.publication_binding {
        return Err(invalid(Problem::Changed));
    }
    let (publisher, file) = read::binding(entry, read, scratch)?;
    if (
        publisher.root,
        publisher.coordination,
        publisher.incarnation,
    ) != (origin.root, origin.coordination, origin.incarnation)
    {
        return Err(invalid(Problem::Changed));
    }
    Ok((publisher, file))
}
