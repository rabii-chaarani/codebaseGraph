use super::*;
pub(super) fn scalar_extension_terms(concept: &Concept) -> Vec<String> {
    let mut values = Vec::new();
    for (key, value) in &concept.extensions {
        match value {
            Value::String(text) => values.push(format!("{key} {text}")),
            Value::Number(number) => values.push(format!("{key} {number}")),
            Value::Bool(value) => values.push(format!("{key} {value}")),
            Value::Array(array) => {
                for value in array {
                    match value {
                        Value::String(text) => values.push(format!("{key} {text}")),
                        Value::Number(number) => values.push(format!("{key} {number}")),
                        Value::Bool(value) => values.push(format!("{key} {value}")),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    values.sort();
    values
}
