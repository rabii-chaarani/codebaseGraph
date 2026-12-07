use super::super::super::state::Endpoint;
use super::super::entries;
use super::{layout, Catalog, LegacyIssue, NativeCatalogEvent};

pub(super) fn record(catalog: &mut Catalog, event: NativeCatalogEvent) -> Result<(), LegacyIssue> {
    match event {
        NativeCatalogEvent::RelationshipGroup {
            table,
            source_multiplicity,
            target_multiplicity,
            direction,
        } => layout::group(
            catalog,
            table,
            (source_multiplicity, target_multiplicity, direction),
        ),
        NativeCatalogEvent::RelationshipEndpoint {
            table,
            source,
            target,
            source_flag,
            target_flag,
            ..
        } => {
            let endpoint = Endpoint {
                table,
                source,
                target,
            };
            entries::push(catalog, endpoint, source_flag || target_flag)
        }
        _ => Ok(()),
    }
}
