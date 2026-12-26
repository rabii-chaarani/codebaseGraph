use super::super::state::Endpoint;
use super::{Catalog, LegacyIssue};

pub(super) fn push(
    catalog: &mut Catalog,
    endpoint: Endpoint,
    flagged: bool,
) -> Result<(), LegacyIssue> {
    if flagged || catalog.endpoint_count >= catalog.endpoints.len() {
        return Err(LegacyIssue::Unknown);
    }
    catalog.endpoints[catalog.endpoint_count] = endpoint;
    catalog.endpoint_count += 1;
    Ok(())
}
