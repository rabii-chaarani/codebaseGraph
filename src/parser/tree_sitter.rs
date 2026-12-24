mod grammar;
pub mod named;
mod projection;
mod traversal;

use super::captures::mark_captures;
use super::fields::{
    first_field_label, named_children_with_indices, node_text, tree_sitter_fields,
};
use super::ParseOutput;
use crate::error::NativeError;
use crate::normalize::SyntaxNode;
use crate::protocol::LanguageProfile;
use tree_sitter::{Node, Parser, Tree};

fn native_tree(source: &str, profile: &LanguageProfile) -> Result<Tree, NativeError> {
    u32::try_from(source.len())
        .map_err(|_| NativeError::InvalidInput("source exceeds Tree-sitter byte range".into()))?;
    let Some(language) = grammar::lookup(profile) else {
        return Err(NativeError::Unsupported(format!(
            "Unsupported native grammar for language {} ({})",
            profile.language, profile.grammar_package
        )));
    };
    let mut parser = Parser::new();
    parser
        .set_language(&language.function.into())
        .map_err(|error| NativeError::Unsupported(error.to_string()))?;
    parser
        .parse(source.as_bytes(), None)
        .ok_or_else(|| NativeError::InvalidInput("tree-sitter parser returned no tree".to_string()))
}

pub(super) fn parse_tree_sitter_source(
    source: &str,
    profile: &LanguageProfile,
) -> Result<ParseOutput, NativeError> {
    let tree = native_tree(source, profile)?;
    let source_bytes = source.as_bytes();
    let mut root = normalize_tree_sitter_node(tree.root_node(), source_bytes);
    let mut diagnostics = Vec::new();
    if !profile.root_node_types.is_empty()
        && !profile
            .root_node_types
            .iter()
            .any(|node_type| node_type == &root.node_type)
    {
        diagnostics.push(format!(
            "Unexpected root node {} for {}",
            root.node_type, profile.language
        ));
    }
    mark_captures(&mut root, profile, &[]);
    Ok(ParseOutput { root, diagnostics })
}

pub(super) fn grammar_node_types(profile: &LanguageProfile) -> Option<&'static str> {
    grammar::lookup(profile).map(|grammar| grammar.types)
}

fn normalize_tree_sitter_node(node: Node<'_>, source_bytes: &[u8]) -> SyntaxNode {
    let fields = tree_sitter_fields(node, source_bytes);
    let children = named_children_with_indices(node)
        .into_iter()
        .map(|(index, child)| {
            let mut normalized = normalize_tree_sitter_node(child, source_bytes);
            normalized.field_name = u32::try_from(index)
                .ok()
                .and_then(|index| node.field_name_for_child(index))
                .map(str::to_string);
            normalized
        })
        .collect();
    let text = node_text(node, source_bytes)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| first_field_label(&fields));
    SyntaxNode {
        node_type: node.kind().to_string(),
        text,
        line_start: Some((node.start_position().row + 1) as i64),
        line_end: Some((node.end_position().row + 1) as i64),
        byte_start: Some(node.start_byte() as i64),
        byte_end: Some(node.end_byte() as i64),
        capture_name: String::new(),
        field_name: None,
        children,
        fields,
    }
}

#[cfg(test)]
mod tests;

pub(crate) fn syntax_grammar(
    profile: &LanguageProfile,
) -> Result<(&'static str, tree_sitter::Language), NativeError> {
    named::admit(profile)?;
    grammar::lookup(profile)
        .map(|g| (g.language, g.function.into()))
        .ok_or_else(|| {
            NativeError::Unsupported(format!(
                "Unsupported native grammar for language {}",
                profile.language
            ))
        })
}
