use super::*;
impl SearchLayer {
    pub(in crate::search_index) fn from_schema(value: &str) -> Self {
        if value == "syntax" {
            Self::Syntax
        } else {
            Self::Semantic
        }
    }

    pub(in crate::search_index) fn as_str(self) -> &'static str {
        match self {
            Self::Semantic => "semantic",
            Self::Syntax => "syntax",
        }
    }
}
