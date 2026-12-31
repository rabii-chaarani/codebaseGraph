use super::*;
use python::Candidate;
mod c;
mod children;
mod exclude;
mod go;
mod parameter;
mod scope;
impl File<'_> {
    pub(super) fn systems_language(&self) -> bool {
        self.c_family() || self.language == "go"
    }
    pub(super) fn c_family(&self) -> bool {
        matches!(self.language, "c" | "cpp")
    }
    fn named(&self, i: usize, text: &str, kind: &'static str) -> Candidate {
        let name = binding::name(&self.nodes[i]).ok_or(Unsupported)?;
        Ok((name == text).then_some((i, kind)))
    }
}

mod bindings;
mod dispatch;
