use super::{decode::Decoder, *};
impl Decoder<'_> {
    pub(super) fn node(
        &mut self,
        i: usize,
        lines: &[usize],
        len: usize,
    ) -> Result<(NamedNode, usize)> {
        let (parent, children, subtree_end, child_index) = self.input.relations(i)?;
        let (bytes, lines) = self.input.span(lines, len)?;
        let width = bytes.len();
        let flags = self.input.number()?;
        let kind = self.symbols.kind(self.word()?, i == 0)?;
        let field = self.symbols.field(self.word()?)?;
        let preview = self.preview(width, children)?;
        let (missing, error, has_error) = flags_for(flags, kind, width, children)?;
        // Zero-cost skipped ERROR leaves have no retained children.
        require(!error || children == 0 || has_error)?;
        let node = NamedNode {
            kind,
            parent,
            subtree_end,
            child_index,
            sibling: 0,
            field,
            bytes,
            lines,
            missing,
            error,
            has_error,
            preview,
        };
        Ok((node, children))
    }

    fn preview(&mut self, width: usize, children: usize) -> Result<Option<String>> {
        let Some(text) = self.word()? else {
            return Ok(None);
        };
        require(children == 0 && !text.is_empty() && text.len() <= width)?;
        let n = text.chars().take(161).count();
        require(n <= 160 && (n == 160 || text.len() == width))?;
        self.budget.preview(text).map(Some)
    }

    pub(super) fn tokens(&mut self, nodes: &[NamedNode]) -> Result<Vec<MissingToken>> {
        let count = self.input.count(5)?;
        let mut tokens = self.budget.reserve(count)?;
        let mut last = 0;
        for _ in 0..count {
            let parent = self.input.number()?;
            let owner = nodes.get(parent).ok_or_else(invalid)?;
            let byte = self.input.number()?;
            require(owner.has_error && owner.preview.is_none() && !owner.missing)?;
            require(last <= byte && owner.bytes.start <= byte && byte <= owner.bytes.end)?;
            last = byte;
            let child_index = self.input.child_index()?;
            let kind = self.symbols.punctuation(self.word()?)?;
            let field = self.symbols.field(self.word()?)?;
            tokens.push(MissingToken {
                parent,
                kind,
                byte,
                child_index,
                field,
            });
        }
        topology::insertions(nodes, &tokens)?;
        Ok(tokens)
    }
}

fn flags_for(
    flags: usize,
    kind: &str,
    width: usize,
    children: usize,
) -> Result<(bool, bool, bool)> {
    let (missing, error, has_error) = (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0);
    require(flags < 8 && error == (kind == "ERROR"))?;
    require(!missing || (width == 0 && !error && children == 0))?;
    // Tree-sitter tests ERROR by symbol but has_error by recovery cost.
    // A skipped input leaf can have the ERROR symbol and zero cost.
    require(!missing || has_error)?;
    Ok((missing, error, has_error))
}
