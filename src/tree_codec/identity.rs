use super::*;

impl<'a> TreeCodec<'a> {
    /// The generation owner must supply the exact compiled grammar fingerprint.
    /// Format one uses native defaults and therefore an empty options field.
    pub fn new(profile: &'a LanguageProfile, fingerprint: [u8; 32]) -> Result<Self> {
        let (selector, language) = crate::parser::tree_sitter::syntax_grammar(profile)?;
        Ok(Self {
            profile,
            selector,
            fingerprint,
            symbols: symbols::Symbols::new(language),
        })
    }

    /// Calculate a path-independent reuse key without parsing source.
    pub fn key(&self, source_hash: [u8; 32]) -> [u8; 32] {
        let mut hash = Sha256::new();
        hash.update(b"codebasegraph.syntax.tree\0");
        for part in [
            FORMAT,
            &source_hash,
            self.profile.language.as_bytes(),
            self.selector.as_bytes(),
            &self.fingerprint,
            b"",
        ] {
            hash.update((part.len() as u64).to_le_bytes());
            hash.update(part);
        }
        hash.finalize().into()
    }
}
