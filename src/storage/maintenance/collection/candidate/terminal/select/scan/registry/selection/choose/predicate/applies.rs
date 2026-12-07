use super::Applies;

impl Applies<'_> {
    pub(in crate::storage::maintenance::collection::candidate::terminal::select::scan::registry::selection::choose) fn matches(
        &self,
        name: &[u8],
        chosen: &[u8],
    ) -> bool {
        name.is_ascii()
            && self.in_pass(name)
            && self.after_name(name)
            && (chosen.is_empty() || name < chosen)
    }
}
