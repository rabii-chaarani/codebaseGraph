use super::{Catalog, LegacyIssue, ENDPOINTS};

pub(super) fn check(catalog: &Catalog) -> Result<(), LegacyIssue> {
    let index = |id| {
        catalog
            .cells
            .iter()
            .position(|cell| cell.id == id)
            .ok_or(LegacyIssue::Unknown)
    };
    let mut matched = [false; ENDPOINTS.len()];
    for endpoint in &catalog.endpoints[..catalog.endpoint_count] {
        let triple = (
            index(endpoint.table)?,
            index(endpoint.source)?,
            index(endpoint.target)?,
        );
        let position = ENDPOINTS
            .iter()
            .position(|entry| *entry == triple)
            .ok_or(LegacyIssue::Unknown)?;
        if matched[position] {
            return Err(LegacyIssue::Unknown);
        }
        matched[position] = true;
    }
    if matched.iter().any(|seen| !*seen) {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}
