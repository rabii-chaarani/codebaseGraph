pub(super) fn lookup(value: &str) -> Option<&'static str> {
    Some(match value {
        value if value.starts_with("query.") => "Query",
        value if value.starts_with("secret.") => "SecretRef",
        value if value.starts_with("doc") => "DocumentationChunk",
        value if value.starts_with("reference") => "Reference",
        _ => return None,
    })
}
