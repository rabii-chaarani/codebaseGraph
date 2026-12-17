use super::*;
impl AuthoringValidator for NoopValidator {
    fn validate(&self, _request: ValidationTarget<'_>) -> Result<(), AuthoringError> {
        Ok(())
    }
}

impl RefreshNotifier for NoopRefreshNotifier {
    fn notify(&self, _event: &RefreshEvent) {}
}
