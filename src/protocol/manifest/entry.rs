use super::ManifestEntry;

impl ManifestEntry {
    #[cfg(test)]
    pub(crate) fn compact(mut self) -> Self {
        if self.node_count == 0 {
            self.node_count = self.node_ids.len();
        }
        if self.edge_count == 0 {
            self.edge_count = self.edge_ids.len();
        }
        self.node_ids.clear();
        self.edge_ids.clear();
        self.node_types.clear();
        self.edge_types.clear();
        self
    }
}
