use super::*;
#[test]
fn deserialized_queries_share_the_default_page_size() {
    let search: SearchConceptsRequest = serde_json::from_str(r#"{"text":"query"}"#).unwrap();
    let nearby: GetNeighborhoodRequest =
        serde_json::from_str(r#"{"bundle_id":"b","concept_id":"c"}"#).unwrap();
    assert_eq!(default_page_size(), 20);
    assert_eq!((search.limit, nearby.limit, nearby.depth), (20, 20, 1));
}
