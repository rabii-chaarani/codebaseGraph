use super::*;
impl File<'_> {
    pub(in super::super) fn lexical_profile(&self) -> bool {
        self.web_language() || self.language == "rust" || self.systems_language()
    }
}
impl File<'_> {
    pub(in super::super) fn scoped_candidate(
        &self,
        i: usize,
        text: &str,
        scope: usize,
        site: usize,
    ) -> Candidate {
        if self.systems_language() {
            return self.system_candidate(i, text, scope, site);
        }
        if self.language != "rust" {
            return self.declaration(i, text, scope);
        }
        self.rust_candidate(i, text, scope, site)
    }
}
