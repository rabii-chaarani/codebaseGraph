use super::*;
use reverse::Reverse;
impl File<'_> {
    pub(super) fn fragment_lookup(&self, name: &str, r: &mut Request) -> Result<Resolution> {
        match self.fragment_status(r)? {
            Resolved => self.unique_declaration(name, r),
            status => Ok(Resolution::missing(status)),
        }
    }
}
impl Reverse<'_> {
    pub(super) fn document_use(
        &mut self,
        file: &File<'_>,
        i: usize,
        target: Option<&str>,
        status: ResolutionStatus,
    ) -> bool {
        match file.role(i) {
            Some(Role::Reference(name)) => Some(name) == target,
            Some(Role::Fragment(name)) if Some(name) == target => {
                if status == Resolved {
                    return true;
                }
                self.walk.issue(file.site(i), "unproven_fragment");
                false
            }
            _ => false,
        }
    }
}
