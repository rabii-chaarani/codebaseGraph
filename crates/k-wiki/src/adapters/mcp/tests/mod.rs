use super::*;
#[test]
fn missing_tool_arguments_default_to_an_empty_object() {
    let message = json!({"params":{"name":"wiki_list_bundles"}});
    let (name, args) = call::parameters(&message);
    assert_eq!(name, "wiki_list_bundles");
    assert_eq!(args, json!({}));
}
