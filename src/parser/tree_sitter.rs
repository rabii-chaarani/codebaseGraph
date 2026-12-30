use crate::error::NativeError;
use crate::protocol::LanguageProfile;
use tree_sitter::Parser;
use tree_sitter::Tree;

pub mod named;
mod projection;
mod traversal;

fn native_tree(source: &str, profile: &LanguageProfile) -> Result<Tree, NativeError> {
    let Some(language) = grammar::lookup(profile) else {
        return Err(NativeError::Unsupported(format!(
            "Unsupported native grammar for language {} ({})",
            profile.language, profile.grammar_package
        )));
    };
    let mut parser = Parser::new();
    parser
        .set_language(&language.language.into())
        .map_err(|error| NativeError::Unsupported(error.to_string()))?;
    parser
        .parse(source.as_bytes(), None)
        .ok_or_else(|| NativeError::InvalidInput("tree-sitter parser returned no tree".into()))
}

pub(super) mod grammar;
pub(crate) fn grammar_node_types(profile: &LanguageProfile) -> Option<&'static str> {
    grammar::lookup(profile).map(|entry| entry.nodes)
}

#[cfg(test)]
mod tests;

pub(crate) fn syntax_grammar(
    profile: &LanguageProfile,
) -> Result<(&'static str, tree_sitter::Language), NativeError> {
    named::validate_profile(profile)?;
    grammar::lookup(profile)
        .map(|g| (g.name, g.language.into()))
        .ok_or_else(|| {
            NativeError::Unsupported(format!(
                "Unsupported native grammar for language {}",
                profile.language
            ))
        })
}
pub(crate) mod fingerprint;
pub(crate) mod pattern;
