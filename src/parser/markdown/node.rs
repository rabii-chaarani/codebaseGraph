use super::*;
pub(super) fn markdown_node<const N: usize>(
    node_type: &str,
    text: &str,
    line_start: i64,
    line_end: i64,
    byte_start: i64,
    byte_end: i64,
    values: [(&str, &str); N],
) -> SyntaxNode {
    let fields = values
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| (key.to_string(), json!(value)))
        .collect();
    SyntaxNode {
        node_type: node_type.to_string(),
        text: text.to_string(),
        span: crate::normalize::SourceSpan {
            line_start: Some(line_start),
            line_end: Some(line_end),
            byte_start: (byte_end != 0).then_some(byte_start),
            byte_end: (byte_end != 0).then_some(byte_end),
        },
        capture_name: String::new(),
        field_name: None,
        children: Vec::new(),
        fields,
    }
}
