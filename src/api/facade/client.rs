use super::*;
#[derive(Debug, Clone)]
pub(crate) struct CoordinatorCodebaseGraphApi {
    client: CoordinatorClient,
}

impl CoordinatorCodebaseGraphApi {
    pub(crate) fn connect(
        selector: RepoSelector,
        refresh: Option<RefreshServiceConfig>,
    ) -> Result<Self, String> {
        CoordinatorClient::connect_or_start(CoordinatorApiConfig::new(selector, refresh))
            .map(|client| Self { client })
    }
}
mod invoke;
mod state;
