mod captures;
mod fields;
mod markdown;
pub(crate) mod tree_sitter;
mod wat;

use crate::error::NativeError;
use crate::normalize::SyntaxNode;
use crate::protocol::{LanguageProfile, SourceSnapshot};

#[derive(Debug, Clone)]
pub(crate) struct ParseOutput {
    pub(crate) root: SyntaxNode,
    pub(crate) diagnostics: Vec<String>,
}

pub(crate) fn parse_file(
    snapshot: &SourceSnapshot,
    profile: &LanguageProfile,
) -> Result<ParseOutput, NativeError> {
    let source = snapshot.source.as_deref().ok_or_else(|| {
        NativeError::InvalidInput(format!(
            "missing source content for scanned file: {}",
            snapshot.path
        ))
    })?;
    parse_source(source, profile)
}

fn parse_source(source: &str, profile: &LanguageProfile) -> Result<ParseOutput, NativeError> {
    if profile.language == "markdown" {
        return Ok(markdown::parse_markdown_source(source, profile));
    }
    tree_sitter::parse_tree_sitter_source(source, profile)
}

pub(crate) fn grammar_node_types(profile: &LanguageProfile) -> Option<&'static str> {
    tree_sitter::grammar_node_types(profile)
}

#[cfg(test)]
mod tests;
