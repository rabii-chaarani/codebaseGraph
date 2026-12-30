use super::*;
use crate::api::contracts::OutputFormat;
use std::cell::Cell;

struct SpyCore {
    calls: Cell<usize>,
}

impl OperationExecutor for SpyCore {
    fn execute(&self, request: &OperationRequest) -> Result<OperationResponse, ApiError> {
        self.calls.set(self.calls.get() + 1);
        Ok(OperationResponse::from_payload(
            request.operation_name(),
            request.output_format(),
            serde_json::json!({"ok": true}),
        ))
    }
}

#[test]
fn execute_operation_delegates_exactly_once() {
    let api = CodebaseGraphApi {
        core: SpyCore {
            calls: Cell::new(0),
        },
    };
    let request = OperationRequest::Refresh(crate::api::RefreshRequest {
        repo: RepoSelector::default(),
        paths: vec![],
        mode: "changed".into(),
        include_fts: false,
        parallel: true,
        progress: false,
        output_format: OutputFormat::Typed,
    });
    let response = api
        .execute_operation(&request)
        .expect("spy operation should succeed");

    assert_eq!(api.core.calls.get(), 1);
    assert_eq!(response.operation, "refresh");
}

#[test]
fn from_core_preserves_registered_operations() {
    let api = CodebaseGraphApi::from_core(ApiCore::new());
    assert!(!api.operation_descriptors().is_empty());
    assert_eq!(
        api.operation_descriptors().len(),
        CodebaseGraphApi::new().operation_descriptors().len()
    );
}
