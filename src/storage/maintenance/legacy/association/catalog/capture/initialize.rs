use super::state::{Catalog, CatalogCell, Endpoint, TABLES};
use crate::storage::maintenance::legacy::association::catalog::schema::endpoints::ENDPOINTS;

pub(in super::super) const RESERVATION_BYTES: usize = std::mem::size_of::<[CatalogCell; TABLES]>()
    + std::mem::size_of::<[Endpoint; ENDPOINTS.len()]>()
    + 2048;

pub(in super::super) fn empty() -> Catalog {
    Catalog {
        cells: [CatalogCell {
            id: u64::MAX,
            seen: false,
            properties: 0,
            columns: 0,
            group: false,
        }; TABLES],
        endpoints: [Endpoint {
            table: u64::MAX,
            source: 0,
            target: 0,
        }; ENDPOINTS.len()],
        endpoint_count: 0,
    }
}
