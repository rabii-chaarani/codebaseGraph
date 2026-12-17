use super::{completion, policy, OperationRequest};
#[test]
fn catalog_does_not_receive_maintenance_projection() {
    let request = OperationRequest::Catalog {
        kind: "schema".into(),
        group: None,
        output_format: crate::api::contracts::OutputFormat::Typed,
    };
    assert!(!completion::projects(&request));
}

#[test]
fn catalog_keeps_graph_leases() {
    let request = OperationRequest::Catalog {
        kind: "schema".into(),
        group: None,
        output_format: crate::api::contracts::OutputFormat::Typed,
    };
    assert!(!policy::operation_may_replace_graph_state(&request));
}
