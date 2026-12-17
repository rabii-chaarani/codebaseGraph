use super::*;
impl CoordinatedRefresh {
    pub fn new(debounce: Duration, mut bundles: Vec<WatchedBundle>) -> Self {
        bundles.sort_by(|left, right| {
            right
                .root
                .len()
                .cmp(&left.root.len())
                .then_with(|| left.bundle_id.cmp(&right.bundle_id))
        });
        Self {
            debounce,
            bundles,
            pending_paths: BTreeSet::new(),
            last_event_at: None,
            generation: 0,
        }
    }

    pub fn enqueue(&mut self, event: RepositoryEvent, observed_at: Duration) {
        for path in event.paths().into_iter().filter(|path| !path.is_empty()) {
            if let Some(path) = paths::normalize_repository_path(path) {
                self.pending_paths.insert(path);
            }
        }
        self.last_event_at = Some(
            self.last_event_at
                .map_or(observed_at, |previous| previous.max(observed_at)),
        );
    }

    pub fn has_pending(&self) -> bool {
        !self.pending_paths.is_empty()
    }

    pub fn flush_if_ready<G, W>(
        &mut self,
        now: Duration,
        graph: &mut G,
        wiki: &mut W,
    ) -> Option<CoordinatedRefreshReport>
    where
        G: GraphRefreshConsumer + ?Sized,
        W: WikiRefreshConsumer + ?Sized,
    {
        let last_event_at = self.last_event_at?;
        if now.saturating_sub(last_event_at) < self.debounce {
            return None;
        }
        self.flush(graph, wiki)
    }

    pub fn shutdown<G, W>(
        &mut self,
        graph: &mut G,
        wiki: &mut W,
    ) -> Option<CoordinatedRefreshReport>
    where
        G: GraphRefreshConsumer + ?Sized,
        W: WikiRefreshConsumer + ?Sized,
    {
        self.flush(graph, wiki)
    }
}
