use super::*;
pub(super) fn scalar_extension_terms(concept: &Concept) -> Vec<String> {
    let mut values = Vec::new();
    for (key, value) in &concept.extensions {
        let items = match value {
            Value::Array(items) => items.as_slice(),
            scalar => std::slice::from_ref(scalar),
        };
        for item in items {
            match item {
                Value::String(text) => values.push(format!("{key} {text}")),
                Value::Number(number) => values.push(format!("{key} {number}")),
                Value::Bool(value) => values.push(format!("{key} {value}")),
                _ => {}
            }
        }
    }
    values.sort();
    values
}

#[cfg(test)]
#[test]
fn only_index_scalars_and_direct_array_elements() {
    let mut concept = Concept::default();
    concept.extensions.insert(
        "key".into(),
        serde_json::json!(["b",false,2,null,["nested"],{"k":"v"}]),
    );
    concept
        .extensions
        .insert("extra".into(), serde_json::json!("a"));
    assert_eq!(
        scalar_extension_terms(&concept),
        ["extra a", "key 2", "key b", "key false"]
    );
}
