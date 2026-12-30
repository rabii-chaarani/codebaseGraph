use super::super::{server::serve_owner, state::remove_owned_state};
use super::*;
use crate::api::RefreshRuntime;
pub(super) struct Worker {
    pub(super) listener: TcpListener,
    pub(super) state: CoordinatorState,
    pub(super) stop: Arc<AtomicBool>,
    pub(super) dispatcher: Arc<ExecutionDispatcher>,
    pub(super) refresh_cancel: RefreshCancellation,
}

pub(super) fn run(
    worker: Worker,
    config: CoordinatorApiConfig,
    lease: CoordinatorLease,
    state_path: std::path::PathBuf,
    mut started: impl FnMut(OwnerStartup),
) {
    started(OwnerStartup::BeforeRefresh);
    let (api, mut maintenance_runtime, mut refresh_runtime) =
        start_services(&config, &worker.dispatcher, worker.refresh_cancel);
    started(OwnerStartup::RefreshStarted(
        refresh_runtime.as_ref().map(RefreshRuntime::state),
    ));

    let identity = config.captured_identity();
    serve_owner(
        worker.listener,
        &api,
        &config.selector,
        identity,
        &worker.state,
        &worker.stop,
        &worker.dispatcher,
    );
    stop(&mut maintenance_runtime, &mut refresh_runtime);
    remove_owned_state(&state_path, &worker.state.token);
    drop(lease);
}
fn stop(
    maintenance_runtime: &mut Option<maintenance::Runtime>,
    refresh_runtime: &mut Option<RefreshRuntime>,
) {
    if let Some(runtime) = maintenance_runtime.as_ref() {
        runtime.request_stop();
    }
    if let Some(runtime) = refresh_runtime.as_mut() {
        runtime.stop_and_join();
    }
    if let Some(runtime) = maintenance_runtime.as_mut() {
        runtime.stop_and_join();
    }
}
fn start_services(
    config: &CoordinatorApiConfig,
    dispatcher: &Arc<ExecutionDispatcher>,
    cancel: RefreshCancellation,
) -> (
    crate::api::CodebaseGraphApi,
    Option<maintenance::Runtime>,
    Option<RefreshRuntime>,
) {
    let root = &config.captured_identity().repo_root;
    if config.captured_identity().validate().is_err()
        || !crate::api::syntax::checked_store(root)
            .is_ok_and(|path| crate::storage::syntax::ready_for_cleanup(&path))
    {
        let (api, refresh) = config.build_api(cancel, None, None);
        return (api, None, refresh);
    }
    let maintenance = maintenance::start(config, dispatcher);
    let (maintenance_runtime, maintenance_client, maintenance_error) = match maintenance {
        Ok((runtime, client)) => (Some(runtime), Some(client), None),
        Err(error) => (None, None, Some(error)),
    };
    let (api, refresh_runtime) = config.build_api(cancel, maintenance_client, maintenance_error);
    (api, maintenance_runtime, refresh_runtime)
}
impl CoordinatorApiConfig {
    pub(super) fn captured_identity(&self) -> &crate::api::context::RepositoryIdentity {
        self.identity
            .as_ref()
            .expect("captured coordinator identity")
    }
}
