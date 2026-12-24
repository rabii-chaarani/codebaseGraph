use super::*;
use std::collections::HashSet;

type Names = HashSet<&'static str>;

pub(super) struct Symbols {
    named: Names,
    anonymous: Names,
    fields: Names,
}

impl Symbols {
    pub(super) fn new(language: tree_sitter::Language) -> Self {
        // Aliases may share spellings. Keep both roles if the grammar permits both.
        let names = |named| {
            (0..language.node_kind_count())
                .map(|id| id as u16)
                .filter(|&id| {
                    language.node_kind_is_visible(id) && language.node_kind_is_named(id) == named
                })
                .filter_map(|id| language.node_kind_for_id(id))
                .collect::<Names>()
        };
        let mut named = names(true);
        named.insert("ERROR");
        let fields = (1..=language.field_count())
            .filter_map(|id| language.field_name_for_id(id as u16))
            .collect();
        Self {
            named,
            anonymous: names(false),
            fields,
        }
    }

    pub(super) fn kind(&self, text: Option<&str>, root: bool) -> Result<&'static str> {
        let name = text.ok_or_else(invalid)?;
        // D02 retains the root even if it is anonymous.
        self.named
            .get(name)
            .or_else(|| self.anonymous.get(name).filter(|_| root))
            .copied()
            .ok_or_else(invalid)
    }

    pub(super) fn punctuation(&self, text: Option<&str>) -> Result<&'static str> {
        self.anonymous
            .get(text.ok_or_else(invalid)?)
            .copied()
            .ok_or_else(invalid)
    }

    pub(super) fn field(&self, text: Option<&str>) -> Result<Option<&'static str>> {
        text.map(|name| self.fields.get(name).copied().ok_or_else(invalid))
            .transpose()
    }
}
