use super::*;
pub(crate) fn supported_syntax_languages() -> Vec<String> {
    let mut languages = built_in_profiles()
        .into_iter()
        .map(|profile| profile.language)
        .collect::<Vec<_>>();
    languages.sort();
    languages
}

pub(super) fn syntax_catalog(language: &str) -> Result<Value, String> {
    let profile = built_in_profiles()
        .into_iter()
        .find(|profile| profile.language == language)
        .ok_or_else(|| unsupported_syntax_language(language))?;
    let node_types = if profile.language == "markdown" {
        markdown_node_types()
    } else {
        tree_sitter_node_types(&profile)?
    };

    Ok(json!({
        "language": profile.language,
        "grammar_package": profile.grammar_package,
        "grammar_version": profile.grammar_version,
        "root_node_types": profile.root_node_types,
        "node_types": node_types,
        "capture_mappings": profile.capture_mappings,
    }))
}

pub(super) fn unsupported_syntax_language(language: &str) -> String {
    format!(
        "Unknown syntax language: {language}. Valid languages: {}",
        supported_syntax_languages().join(", ")
    )
}
