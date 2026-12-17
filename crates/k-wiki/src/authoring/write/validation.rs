use super::document::ParsedDocument;
use super::*;
use yaml_serde::Value as YamlValue;
impl AuthoringValidator for ConformanceAuthoringValidator {
    fn validate(&self, request: ValidationTarget<'_>) -> Result<(), AuthoringError> {
        let parsed = parse_document(request.content)?;
        match request.kind {
            ValidationTargetKind::BundleIndex => {
                required_frontmatter_string(&parsed, "okf_version", request.source_path)?;
            }
            ValidationTargetKind::ConceptPage => {
                required_frontmatter_string(&parsed, "type", request.source_path)?;
                if parsed.frontmatter.contains_key("okf_version") {
                    return Err(AuthoringError::invalid_frontmatter(format!(
                        "{} must not declare okf_version",
                        request.source_path
                    )));
                }
            }
        }
        Ok(())
    }
}

fn required_frontmatter_string(
    document: &ParsedDocument,
    field: &str,
    source_path: &str,
) -> Result<(), AuthoringError> {
    if document
        .frontmatter
        .get(field)
        .and_then(YamlValue::as_str)
        .is_some_and(|value| !value.trim().is_empty())
    {
        return Ok(());
    }
    Err(AuthoringError::invalid_frontmatter(format!(
        "{source_path} requires a non-empty `{field}` field"
    )))
}
