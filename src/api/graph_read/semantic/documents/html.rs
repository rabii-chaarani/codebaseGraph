use super::*;
impl File<'_> {
    pub(super) fn html_role(&self, i: usize) -> Option<Role<'_>> {
        if self.nodes[i].kind != "attribute_value" {
            return None;
        }
        let (tag, name) = self.attribute_names(i)?;
        let value = self.literal(i)?;
        match (tag.as_str(), name.as_str()) {
            (_, "id") => tokens::valid(value).map(Role::Declaration),
            ("a" | "area", "href") => tokens::valid(value.strip_prefix('#')?).map(Role::Reference),
            ("label" | "output", "for")
            | ("input", "list")
            | (
                _,
                "aria-labelledby" | "aria-describedby" | "aria-controls" | "aria-activedescendant",
            ) => tokens::valid(value).map(Role::Reference),
            _ => None,
        }
    }
}
