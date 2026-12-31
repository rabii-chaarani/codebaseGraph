use super::*;
mod python;
impl File<'_> {
    pub(super) fn lookup(&self, index: usize, request: &mut Request) -> Result<Resolution> {
        if documents::local(self.language) {
            return self.document_lookup(index, request);
        }
        if self.procedural() {
            return self.procedure_lookup(index, request);
        }
        if self.lexical_profile() {
            return self.lexical(index, request);
        }
        self.python_lookup(index, request)
    }
}
