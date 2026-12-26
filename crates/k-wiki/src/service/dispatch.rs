use super::*;

// Keep the operation mapping exhaustive, like the API descriptor registry.
macro_rules! dispatch {
    ($($variant:ident => $handler:ident,)+) => {
        impl WikiOperationExecutor for LocalWikiService {
            fn execute(&self, request: &WikiOperationRequest) -> OperationResult {
                match request {
                    $(WikiOperationRequest::$variant(input) => self.$handler(input),)+
                }
            }
        }
    };
}
dispatch! {
    Health => health,
    ValidateBundle => validate_bundle,
    CheckLinks => check_links,
    CreateBundle => create_bundle,
    CreatePage => create_page,
    PopulatePage => populate_page,
    RecordMemory => on_record_memory,
    RecallMemory => on_recall_memory,
    TransitionMemory => on_transition_memory,
    BuildProjection => build_projection,
    ListBundles => list_bundles,
    GetDirectory => get_directory,
    GetConcept => get_concept,
    SearchConcepts => search_concepts,
    GetBacklinks => get_backlinks,
    GetNeighborhood => get_neighborhood,
    GetDiagnostics => get_diagnostics,
    GetRecentChanges => get_recent_changes,
    BuildSite => build_site,
    RenderSite => render_site,
}
