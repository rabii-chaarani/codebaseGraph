use super::*;
impl SearchLayer {
    pub(in crate::search_index) fn code(self) -> u8 {
        match self {
            Self::Semantic => 0,
            Self::Syntax => 1,
        }
    }

    pub(in crate::search_index) fn from_code(code: u8) -> Option<Self> {
        self::decode(code)
    }
}
pub(super) fn decode(code: u8) -> Option<SearchLayer> {
    match code {
        0 => Some(SearchLayer::Semantic),
        1 => Some(SearchLayer::Syntax),
        _ => None,
    }
}
