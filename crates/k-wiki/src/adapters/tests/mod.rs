use super::*;
#[test]
fn transport_conversion_preserves_details_and_retryability() {
    let details = serde_json::json!({"line":3});
    let api = crate::api::WikiApiError::new("code", "message")
        .details(details.clone())
        .retryable(true);
    assert_eq!(
        TransportError::from(api),
        TransportError::new("code", "message")
            .with_details(details)
            .retryable(true)
    );
}
