use super::AuthoringError;
use crate::source_document::{split_frontmatter, yaml_error_message};
use std::collections::BTreeMap;
use yaml_serde::Value as YamlValue;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParsedDocument {
    pub frontmatter: BTreeMap<String, YamlValue>,
    pub body_markdown: String,
}

pub fn parse_document(content: &str) -> Result<ParsedDocument, AuthoringError> {
    let split = split_frontmatter(content);
    if split.missing_closing_delimiter {
        return Err(AuthoringError::invalid_frontmatter(
            "frontmatter is missing a closing delimiter",
        ));
    }
    let Some(yaml) = split.frontmatter else {
        return Ok(ParsedDocument {
            body_markdown: content.to_string(),
            ..Default::default()
        });
    };
    let frontmatter = fields(yaml, split.frontmatter_start_line)?;
    Ok(ParsedDocument {
        frontmatter,
        body_markdown: split.body.to_string(),
    })
}

fn fields(yaml: &str, line: usize) -> Result<BTreeMap<String, YamlValue>, AuthoringError> {
    if yaml.trim().is_empty() {
        return Ok(BTreeMap::new());
    }
    yaml_serde::from_str::<BTreeMap<String, YamlValue>>(yaml).map_err(|error| {
        AuthoringError::invalid_frontmatter(yaml_error_message(
            &error,
            "frontmatter must be a valid YAML mapping",
            line,
        ))
    })
}
pub fn render_document(
    frontmatter: &BTreeMap<String, YamlValue>,
    body_markdown: &str,
) -> Result<String, AuthoringError> {
    if frontmatter.is_empty() {
        return Ok(body_markdown.to_string());
    }

    let yaml = yaml_serde::to_string(frontmatter).map_err(|_| {
        AuthoringError::invalid_frontmatter("frontmatter YAML serialization failed")
    })?;

    Ok(format!("---\n{yaml}---\n{body_markdown}"))
}
