use super::*;
fn profiles() -> impl Iterator<Item = LanguageProfile> {
    built_in_profiles()
        .into_iter()
        .filter(|p| grammar_node_types(p).is_some())
}
pub(super) fn profile(language: &str) -> Result<LanguageProfile> {
    profiles()
        .find(|p| p.language == language)
        .ok_or_else(|| invalid("unsupported syntax language"))
}
/// Identity shared by the syntax writer and native query consumer.
pub fn syntax_fingerprint(language: &str) -> Result<[u8; 32]> {
    crate::parser::tree_sitter::fingerprint::compiled(&profile(language)?).map_err(invalid)
}
pub(super) fn languages() -> Vec<String> {
    let mut names: Vec<_> = profiles().map(|p| p.language).collect();
    names.sort_unstable();
    names
}
