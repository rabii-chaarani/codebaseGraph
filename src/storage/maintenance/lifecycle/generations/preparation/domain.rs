use std::path::Path;

use super::failure::PreparationError;
use crate::storage::layout::managed::ManagedLayout;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

pub(super) fn verify(
    storage: &Path,
    domain: &ReferenceDomain,
) -> Result<ManagedLayout, PreparationError> {
    let layout = ManagedLayout::new(storage);
    let actual = ReferenceDomain::managed(&layout).map_err(PreparationError::Observation)?;
    if !actual.same_scope(domain) || !domain.revalidate().map_err(PreparationError::Observation)? {
        return Err(PreparationError::ConfigurationChanged);
    }
    Ok(layout)
}
