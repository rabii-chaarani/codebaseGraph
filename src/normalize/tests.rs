use super::*;
use serde_json::json;

fn declaration() -> SyntaxNode {
    SyntaxNode {
        node_type: "declaration".into(),
        text: String::new(),
        line_start: None,
        line_end: None,
        byte_start: None,
        byte_end: None,
        capture_name: String::new(),
        field_name: None,
        children: vec![],
        fields: BTreeMap::new(),
    }
}

#[test]
fn contextual_mapping_precedes_fallback_and_keeps_manifest_order() {
    let node = declaration();
    let mappings: Vec<CaptureMapping> = serde_json::from_value(json!([
        {"capture_name":"fallback","parser_node_types":["declaration"],"target_node_type":"variable"},
        {"capture_name":"member","parser_node_types":["declaration"],"target_node_type":"field","context_rule":" Inside Class "},
        {"capture_name":"second","parser_node_types":["declaration"],"target_node_type":"field","context_rule":"inside class"}
    ])).unwrap();
    let ancestors = ["struct_specifier".into()];
    assert_eq!(
        mapping_for_syntax_node(&node, &mappings, &ancestors)
            .unwrap()
            .capture_name,
        "member"
    );
    assert_eq!(
        mapping_for_syntax_node(&node, &mappings, &[])
            .unwrap()
            .capture_name,
        "fallback"
    );
    assert!(context::matches(
        "inside impl",
        &node,
        &["impl_item".into()]
    ));
}
