use super::consumers::{dispatch_graph, dispatch_wiki};
use super::*;
impl CoordinatedRefresh {
    pub(super) fn flush<G, W>(
        &mut self,
        graph: &mut G,
        wiki: &mut W,
    ) -> Option<CoordinatedRefreshReport>
    where
        G: GraphRefreshConsumer + ?Sized,
        W: WikiRefreshConsumer + ?Sized,
    {
        let (graph_paths, wiki_changes) = self.take_changes()?;
        self.generation += 1;
        let wiki_paths = wiki_changes
            .iter()
            .map(|change| format!("{}/{}", change.bundle_id, change.path))
            .collect();
        let graph_status = dispatch_graph(graph, &graph_paths);
        let wiki_status = dispatch_wiki(wiki, &wiki_changes);

        Some(report(
            self.generation,
            graph_paths,
            graph_status,
            wiki_paths,
            wiki_status,
        ))
    }
    fn take_changes(&mut self) -> Option<(Vec<String>, Vec<RepositoryChange>)> {
        if self.pending_paths.is_empty() {
            self.last_event_at = None;
            return None;
        }

        let paths = std::mem::take(&mut self.pending_paths);
        self.last_event_at = None;
        let (graph_paths, wiki_changes) = self.partition(paths);
        if graph_paths.is_empty() && wiki_changes.is_empty() {
            return None;
        }

        Some((graph_paths, wiki_changes))
    }
}
fn report(
    generation: u64,
    graph_paths: Vec<String>,
    graph_status: ConsumerRefreshStatus,
    wiki_paths: Vec<String>,
    wiki_status: ConsumerRefreshStatus,
) -> CoordinatedRefreshReport {
    CoordinatedRefreshReport {
        generation,
        graph: ConsumerRefreshReport {
            changed_paths: graph_paths,
            status: graph_status,
        },
        wiki: ConsumerRefreshReport {
            changed_paths: wiki_paths,
            status: wiki_status,
        },
    }
}
