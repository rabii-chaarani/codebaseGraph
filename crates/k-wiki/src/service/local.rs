use super::*;
impl LocalWikiService {
    pub fn new(bundle_roots: Vec<PathBuf>) -> Self {
        Self {
            bundle_roots,
            projection: Mutex::new(None),
            authoring: None,
        }
    }

    pub fn with_authoring(mut self, authoring: impl AuthoringOperations + 'static) -> Self {
        self.authoring = Some(Box::new(authoring));
        self
    }

    pub fn into_api(self) -> OkfWikiApi<Self> {
        OkfWikiApi::new(self)
    }

    pub(super) fn authoring(&self) -> Result<&dyn AuthoringOperations, WikiApiError> {
        self.authoring.as_deref().ok_or_else(|| {
            WikiApiError::new(
                "invalid_request",
                "controlled authoring is not configured for this wiki",
            )
        })
    }
}
