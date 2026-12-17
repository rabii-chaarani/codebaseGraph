use super::*;
impl<V, R> AuthoringService<V, R>
where
    V: AuthoringValidator,
    R: RefreshNotifier,
{
    pub(super) fn check_bundle(&self, request: &CreateBundleRequest) -> Result<(), AuthoringError> {
        if request.bundle_id.trim().is_empty() {
            return Err(AuthoringError::invalid_request(
                "bundle_id must not be blank",
            ));
        }
        if request.okf_version.trim().is_empty() {
            return Err(AuthoringError::invalid_request(
                "okf_version must not be blank",
            ));
        }

        {
            let bundles = self
                .bundles
                .read()
                .map_err(|_| AuthoringError::invalid_request("bundle registry is poisoned"))?;
            if bundles.contains_key(&request.bundle_id) {
                return Err(AuthoringError::bundle_exists(&request.bundle_id));
            }
        }
        Ok(())
    }
}
