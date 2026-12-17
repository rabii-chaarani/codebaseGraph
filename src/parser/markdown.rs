use super::captures::mapping_for_capture_name;
use super::ParseOutput;
use crate::normalize::SyntaxNode;
use crate::protocol::LanguageProfile;
use serde_json::json;
use std::collections::BTreeMap;

mod node;
mod sections;
use node::markdown_node;
pub(super) fn parse_markdown_source(source: &str, profile: &LanguageProfile) -> ParseOutput {
    let mut root = SyntaxNode {
        node_type: "Module".to_string(),
        text: String::new(),
        line_start: None,
        line_end: None,
        byte_start: None,
        byte_end: None,
        capture_name: String::new(),
        field_name: None,
        children: Vec::new(),
        fields: BTreeMap::new(),
    };

    document(source, profile, &mut root);
    for section in sections::markdown_sections(source) {
        chunk(section, profile, &mut root);
    }
    ParseOutput {
        root,
        diagnostics: Vec::new(),
    }
}

fn document(source: &str, profile: &LanguageProfile, root: &mut SyntaxNode) {
    let total_lines = source.lines().count().max(1) as i64;
    push_markdown_capture(
        profile,
        "doc.source",
        markdown_node(
            "DocumentationSource",
            source,
            1,
            total_lines,
            0,
            source.len() as i64,
            [("name", ""), ("text", &summary(source))],
        ),
        root,
    );
}
fn chunk(section: MarkdownSection, profile: &LanguageProfile, root: &mut SyntaxNode) {
    let heading = if section.heading.is_empty() {
        "section".to_string()
    } else {
        section.heading.clone()
    };
    push_markdown_capture(
        profile,
        "doc.chunk",
        markdown_node(
            "DocumentationChunk",
            &section.text,
            section.line_start,
            section.line_end,
            0,
            0,
            [
                ("name", heading.as_str()),
                ("heading", section.heading.as_str()),
                ("text", summary(&section.text).as_str()),
            ],
        ),
        root,
    );
}
fn push_markdown_capture(
    profile: &LanguageProfile,
    capture_name: &str,
    mut node: SyntaxNode,
    root: &mut SyntaxNode,
) {
    let Some(mapping) = mapping_for_capture_name(&profile.capture_mappings, capture_name) else {
        return;
    };
    node.capture_name = mapping.capture_name.clone();
    root.children.push(node);
}

#[derive(Debug, Clone)]
struct MarkdownSection {
    heading: String,
    line_start: i64,
    line_end: i64,
    text: String,
}

fn summary(text: &str) -> String {
    text.trim().chars().take(2000).collect()
}

#[cfg(test)]
#[test]
fn headings_require_whitespace_and_at_most_six_markers() {
    let lines = ["#Heading", " ###### Good", "####### Nope"];
    assert_eq!(sections::headings(&lines), vec![(2, "Good".into())]);
}
