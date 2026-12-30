use crate::{error::NativeError, protocol::LanguageProfile};
use std::ops::{Range, RangeInclusive};

/// Owned preorder projection. Indices are local to this parse.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct NamedTree {
    /// Root first, followed by all named descendants in document order.
    pub nodes: Vec<NamedNode>,
    /// Missing punctuation has no named ordinal. Keep its insertion site.
    pub missing_tokens: Vec<MissingToken>,
}

/// An anonymous token inserted by the parser during error recovery.
#[derive(Debug, PartialEq, Eq)]
pub struct MissingToken {
    /// Preorder index of the nearest retained ancestor.
    pub parent: usize,
    /// Grammar spelling, including any alias applied at this position.
    pub kind: &'static str,
    /// Insertion offset in the original UTF-8 input.
    pub byte: usize,
    pub child_index: usize,
    /// Native field on the immediate edge, even when the parent is omitted.
    pub field: Option<&'static str>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct NamedNode {
    /// Grammar spelling, including any alias applied at this position.
    pub kind: &'static str,
    /// Nearest retained ancestor, absent only for the root.
    pub parent: Option<usize>,
    /// Exclusive end of this node's contiguous subtree.
    pub subtree_end: usize,
    /// Position among all native children, including punctuation.
    pub child_index: usize,
    /// Position among retained children of the nearest retained parent.
    pub sibling: usize,
    /// Native field on the immediate edge, even when the parent is omitted.
    pub field: Option<&'static str>,
    /// Zero-based, end-exclusive source offsets.
    pub bytes: Range<usize>,
    /// One-based rows containing the native start and exclusive end points.
    pub lines: RangeInclusive<usize>,
    /// A named symbol inserted during recovery.
    pub missing: bool,
    /// Tree-sitter classified this node as an ERROR.
    pub error: bool,
    /// Includes errors in descendants.
    pub has_error: bool,
    /// At most 160 Unicode scalars from a nonempty native leaf.
    pub preview: Option<String>,
}

/// Parse without capture mappings. Syntax errors are retained in the tree.
///
/// The input must fit Tree-sitter's 32-bit byte coordinates. The returned
/// snapshot owns its previews and borrows names from the compiled grammar.
/// It can outlive both the input string and the native parser.
///
/// # Errors
///
/// Returns [NativeError::Unsupported] for an unknown or incompatible grammar
/// and [NativeError::InvalidInput] for oversized input or an absent tree.
pub fn parse_named_tree(source: &str, profile: &LanguageProfile) -> Result<NamedTree, NativeError> {
    u32::try_from(source.len())
        .map_err(|_| NativeError::InvalidInput("source exceeds Tree-sitter byte range".into()))?;
    validate_profile(profile)?;
    let tree = super::native_tree(source, profile)?;
    Ok(super::traversal::collect(tree.walk(), source))
}

pub(super) fn validate_profile(profile: &LanguageProfile) -> Result<(), NativeError> {
    if matches!(profile.language.as_str(), "markdown" | "mdx") {
        return Err(NativeError::Unsupported(format!(
            "Unsupported native grammar for language {}",
            profile.language
        )));
    }
    if profile_conflicts(profile) {
        return Err(NativeError::Unsupported(format!(
            "Unsupported native grammar for language {} ({})",
            profile.language, profile.grammar_package
        )));
    }
    Ok(())
}

fn profile_conflicts(profile: &LanguageProfile) -> bool {
    if profile.grammar_package.is_empty() {
        return false;
    }
    let mut probe = profile.clone();
    probe.grammar_package.clear();
    let Some(by_name) = super::grammar::lookup(&probe) else {
        return false;
    };
    probe.language.clear();
    probe.grammar_package.clone_from(&profile.grammar_package);
    let same_grammar = super::grammar::lookup(&probe).is_some_and(|candidate| {
        let expected: tree_sitter::Language = by_name.language.into();
        let actual: tree_sitter::Language = candidate.language.into();
        expected == actual
    });
    let explicit_tsx = (profile.language.as_str(), profile.grammar_package.as_str())
        == ("tsx", "tree_sitter_typescript");
    !same_grammar && !explicit_tsx
}
