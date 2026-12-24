use super::{budget::Budget, reader::Reader, symbols::Symbols, *};

pub(super) struct Decoder<'a> {
    pub input: Reader<'a>,
    pub budget: Budget,
    pub symbols: &'a Symbols,
    pub words: Vec<&'a str>,
    pub count: usize,
}
pub(super) fn payload(raw: &[u8], key: [u8; 32], symbols: &Symbols) -> Result<DecodedTree> {
    let mut input = Reader(raw);
    require(input.take(FORMAT.len())? == FORMAT && input.take(32)? == key)?;
    let mut budget = Budget::new();
    let count = input.count(2)?;
    let words = budget.reserve(count)?;
    let mut d = Decoder {
        input,
        budget,
        symbols,
        words,
        count,
    };
    let source_len = d.input.number()?;
    let line_starts = d.lines(source_len)?;
    let nodes = d.nodes(&line_starts, source_len)?;
    let missing_tokens = d.tokens(&nodes)?;
    require(d.input.0.is_empty() && d.words.len() == count)?;
    Ok(DecodedTree {
        source_len,
        line_starts,
        tree: NamedTree {
            nodes,
            missing_tokens,
        },
    })
}

impl<'a> Decoder<'a> {
    pub(super) fn word(&mut self) -> Result<Option<&'a str>> {
        let id = self.input.number()?;
        if id == 0 {
            return Ok(None);
        }
        require(id <= self.count)?;
        if id == self.words.len() + 1 {
            self.words.push(self.input.text()?);
        }
        self.words
            .get(id - 1)
            .copied()
            .map(Some)
            .ok_or_else(invalid)
    }

    fn lines(&mut self, len: usize) -> Result<Vec<usize>> {
        let count = self.input.count(1)?;
        require(count > 0 && count - 1 <= len)?;
        let mut starts = self.budget.reserve(count)?;
        let mut offset = 0usize;
        starts.push(offset);
        for _ in 1..count {
            let delta = self.input.number()?;
            require(delta != 0 && delta <= len - offset)?;
            offset += delta;
            starts.push(offset);
        }
        Ok(starts)
    }
    fn nodes(&mut self, lines: &[usize], len: usize) -> Result<Vec<NamedNode>> {
        let count = self.input.count(10)?;
        require(count > 0)?;
        let mut nodes = self.budget.reserve(count)?;
        let mut path = topology::Path::new(&mut self.budget, count)?;
        for index in 0..count {
            let (mut node, children) = self.node(index, lines, len)?;
            require(node.subtree_end <= count)?;
            path.enter(&nodes, &mut node, children)?;
            nodes.push(node);
        }
        path.finish(&nodes)?;
        Ok(nodes)
    }
}
