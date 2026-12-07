use super::super::schema::endpoints::ENDPOINTS;

pub(in crate::storage::maintenance::legacy::association::catalog) const TABLES: usize = 112;

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance::legacy::association::catalog) struct CatalogCell {
    pub(in crate::storage::maintenance::legacy::association::catalog) id: u64,
    pub(in crate::storage::maintenance::legacy::association::catalog) seen: bool,
    pub(in crate::storage::maintenance::legacy::association::catalog) properties: u32,
    pub(in crate::storage::maintenance::legacy::association::catalog) columns: u32,
    pub(in crate::storage::maintenance::legacy::association::catalog) group: bool,
}

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance::legacy::association::catalog) struct Endpoint {
    pub(in crate::storage::maintenance::legacy::association::catalog) table: u64,
    pub(in crate::storage::maintenance::legacy::association::catalog) source: u64,
    pub(in crate::storage::maintenance::legacy::association::catalog) target: u64,
}

pub(in crate::storage::maintenance::legacy::association::catalog) struct Catalog {
    pub(in crate::storage::maintenance::legacy::association::catalog) cells: [CatalogCell; TABLES],
    pub(in crate::storage::maintenance::legacy::association::catalog) endpoints:
        [Endpoint; ENDPOINTS.len()],
    pub(in crate::storage::maintenance::legacy::association::catalog) endpoint_count: usize,
}
