use super::super::super::super::super::{
    invalid, AdmissionError, DirectLayout, ManagedLayout, Problem,
};
use super::super::{BoundConfiguration, ReferenceDomain};

pub(super) fn from_binding(
    binding: &BoundConfiguration,
) -> Result<ReferenceDomain, AdmissionError> {
    let domain = if let Some(pair) = &binding.direct {
        ReferenceDomain::direct(&DirectLayout::new(&pair.database, &pair.manifest))
    } else {
        ReferenceDomain::managed(&ManagedLayout::new(&binding.storage))
    };
    domain.map_err(|_| invalid(Problem::InvalidRecord))
}
