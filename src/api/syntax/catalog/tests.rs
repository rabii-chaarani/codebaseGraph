use super::*;

#[test]
fn syntax_catalog_retains_native_named_nodes_and_fields() {
    for (language, kinds) in [
        ("rust", ["function_item", "identifier"]),
        ("css", ["stylesheet", "rule_set"]),
        ("typescript", ["interface_declaration", "identifier"]),
        ("tsx", ["jsx_element", "interface_declaration"]),
        ("javascript", ["function_declaration", "jsx_element"]),
        ("html", ["document", "element"]),
        ("webassembly", ["root", "module_field_func"]),
    ] {
        let value = catalog("syntax", &json!({"language":language})).unwrap();
        let nodes = value["nodes"].as_array().unwrap();
        assert_eq!(value["language"], language);
        assert!(value.get("capture_mappings").is_none());
        for kind in kinds {
            let node = nodes
                .iter()
                .find(|n| n["type"] == kind && n["named"] == true)
                .unwrap_or_else(|| panic!("{language} {kind}"));
            if kind == "function_item" {
                assert!(node["fields"].get("name").is_some());
            }
        }
    }
}

#[test]
fn syntax_catalog_rejects_missing_and_unsupported_languages() {
    assert!(catalog("syntax", &json!({})).is_err());
    for name in ["markdown", "mdx", "custom"] {
        assert!(catalog("syntax", &json!({"language":name})).is_err());
    }
    let languages = languages();
    assert!(!languages.is_empty());
    assert!(languages.windows(2).all(|p| p[0] < p[1]));
}
