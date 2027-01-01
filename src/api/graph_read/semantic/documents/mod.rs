use super::*;
mod attribute;
mod base;
mod css;
mod fragment;
mod html;
mod links;
mod operand;
mod references;
mod tokens;

pub(super) fn local(language: &str) -> bool {
    matches!(language, "html" | "css")
}

enum Role<'a> {
    Declaration(&'a str),
    Reference(&'a str),
    Fragment(&'a str),
}

impl File<'_> {
    fn role(&self, i: usize) -> Option<Role<'_>> {
        match self.language {
            "html" => self.html_role(i),
            "css" => self.css_role(i),
            _ => None,
        }
    }
    fn evidence(&self) -> &'static str {
        if self.language == "html" {
            "html_id"
        } else {
            "css_custom_property"
        }
    }

    pub(super) fn document_lookup(&self, i: usize, r: &mut Request) -> Result<Resolution> {
        if self.nodes[0].has_error {
            return Ok(Resolution::missing(Unsupported));
        }
        let name = match self.role(i) {
            Some(Role::Fragment(name)) => return self.fragment_lookup(name, r),
            Some(Role::Declaration(text) | Role::Reference(text)) => text,
            _ => return Ok(Resolution::missing(Unsupported)),
        };
        self.unique_declaration(name, r)
    }
}
