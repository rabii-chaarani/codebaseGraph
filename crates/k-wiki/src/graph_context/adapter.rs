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

    pub fn search(&self, repository_root: &Path, query: &str) -> GraphContextSummary {
        let Some(client) = &self.client else {
            return summary(GraphContextStatus::Disabled, Vec::new());
        };
        match client.search(repository_root, query, self.result_limit) {
            Ok(payload) => summary(
                GraphContextStatus::Available,
                translation::results(&payload, self.result_limit),
            ),
            Err(_) => summary(GraphContextStatus::Degraded, Vec::new()),
        }
    }

    pub fn context(
        &self,
        repository_root: &Path,
        node_id: &str,
        node_type: &str,
    ) -> GraphContextSummary {
        let Some(client) = &self.client else {
            return summary(GraphContextStatus::Disabled, Vec::new());
        };
        match client.context(repository_root, node_id, node_type, self.result_limit) {
            Ok(payload) => summary(
                GraphContextStatus::Available,
                translation::context(&payload, self.result_limit),
            ),
            Err(_) => summary(GraphContextStatus::Degraded, Vec::new()),
        }
    }
}

fn summary(status: GraphContextStatus, items: Vec<GraphContextItem>) -> GraphContextSummary {
    GraphContextSummary { status, items }
}
