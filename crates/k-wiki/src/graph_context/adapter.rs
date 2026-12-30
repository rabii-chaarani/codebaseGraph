use super::*;
impl<C> GraphContextAdapter<C>
where
    C: GraphClient,
{
    pub fn disabled() -> Self {
        Self {
            client: None,
            result_limit: MAX_RESULTS,
        }
    }

    pub fn new(client: C) -> Self {
        Self {
            client: Some(client),
            result_limit: MAX_RESULTS,
        }
    }

    pub fn with_result_limit(mut self, limit: usize) -> Self {
        self.result_limit = limit.clamp(1, MAX_RESULTS);
        self
    }

    fn fetch(&self, load: impl FnOnce(&C) -> Result<Value, String>) -> GraphContextSummary {
        let Some(client) = &self.client else {
            return summary(GraphContextStatus::Disabled, Vec::new());
        };
        match load(client) {
            Ok(payload) => summary(
                GraphContextStatus::Available,
                translation::syntax_items(&payload, self.result_limit),
            ),
            Err(_) => summary(GraphContextStatus::Degraded, Vec::new()),
        }
    }
    pub fn search(&self, repository_root: &Path, query: &str) -> GraphContextSummary {
        self.fetch(|client| client.search(repository_root, query, self.result_limit))
    }

    pub fn context(
        &self,
        repository_root: &Path,
        node_id: &str,
        node_type: &str,
    ) -> GraphContextSummary {
        self.fetch(|client| client.context(repository_root, node_id, node_type, self.result_limit))
    }
}

fn summary(status: GraphContextStatus, items: Vec<GraphContextItem>) -> GraphContextSummary {
    GraphContextSummary { status, items }
}
