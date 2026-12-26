use super::*;
impl StorageExecution {
    pub(in crate::api::materialization) fn abort_with_cleanup(
        self,
        primary_error: String,
    ) -> String {
        match self {
            Self::Direct {
                session, workspace, ..
            } => {
                let mut cleanup_errors = Vec::new();
                if let Err(error) = cleanup_direct_candidate(&session) {
                    cleanup_errors.push(error);
                }
                if let Err(error) = workspace.abort(Some(primary_error.clone())) {
                    cleanup_errors.push(error.to_string());
                }
                append_cleanup_errors(primary_error, cleanup_errors)
            }
            Self::Managed { session, .. } => append_cleanup_error(
                primary_error.clone(),
                session
                    .abort(Some(primary_error))
                    .err()
                    .map(|error| error.to_string()),
            ),
        }
    }
}
