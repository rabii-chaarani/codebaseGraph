use super::{projection::Projection, *};
use std::{
    collections::BTreeMap,
    ops::{Range, RangeInclusive},
};
use tree_sitter::{QueryCapture, QueryCursor, QueryCursorOptions, StreamingIterator, Tree};

pub(crate) struct Capture {
    pub ordinal: Option<usize>,
    pub capture: String,
    pub kind: &'static str,
    pub field: Option<&'static str>,
    pub bytes: Range<usize>,
    pub lines: RangeInclusive<usize>,
    pub child_count: usize,
}
pub(crate) struct Group {
    pub pattern: usize,
    pub bytes: Range<usize>,
    pub captures: Vec<Capture>,
}
pub(crate) struct Batch {
    pub groups: Vec<Group>,
    pub truncated: bool,
    pub overflow: bool,
}
type Order = (usize, usize, usize, usize);
type Selected<'a> = BTreeMap<Order, Vec<QueryCapture<'a>>>;

fn order(m: &tree_sitter::QueryMatch<'_, '_>, sequence: usize) -> Order {
    let start = m
        .captures
        .iter()
        .map(|c| c.node.start_byte())
        .min()
        .unwrap_or(0);
    let end = m
        .captures
        .iter()
        .map(|c| c.node.end_byte())
        .max()
        .unwrap_or(0);
    (start, end, m.pattern_index, sequence)
}

impl Pattern {
    pub fn run(
        &self,
        tree: &Tree,
        source: &[u8],
        limit: usize,
        budget: usize,
        control: &Control<'_>,
    ) -> Result<Batch> {
        let (selected, truncated, overflow) = self.select(tree, source, limit, budget, control)?;
        let groups = self.project(tree, selected, control)?;
        Ok(Batch {
            groups,
            truncated,
            overflow,
        })
    }

    fn select<'tree>(
        &self,
        tree: &'tree Tree,
        source: &[u8],
        limit: usize,
        budget: usize,
        control: &Control<'_>,
    ) -> Result<(Selected<'tree>, bool, bool)> {
        let mut cursor = QueryCursor::new();
        cursor.set_match_limit(4096);
        let mut selected = Selected::new();
        let mut stop = |_: &tree_sitter::QueryCursorState| control.stopped();
        let options = QueryCursorOptions::new().progress_callback(&mut stop);
        let mut stream =
            cursor.matches_with_options(&self.query, tree.root_node(), source, options);
        let mut count = 0;
        let mut retained = 0;
        while let Some(m) = stream.next() {
            control.check()?;
            let key = order(m, count);
            count += 1;
            retain(&mut selected, key, m.captures, limit, budget, &mut retained)?;
        }
        drop(stream);
        control.check()?;
        Ok((selected, count > limit, cursor.did_exceed_match_limit()))
    }

    fn capture(&self, locations: &Projection, c: QueryCapture<'_>) -> Result<Capture> {
        let n = c.node;
        let location = locations.get(n)?;
        Ok(Capture {
            ordinal: location.ordinal,
            field: location.field,
            kind: n.kind(),
            capture: self.query.capture_names()[c.index as usize].into(),
            bytes: n.byte_range(),
            lines: n.start_position().row + 1..=n.end_position().row + 1,
            child_count: n.child_count(),
        })
    }

    fn project(
        &self,
        tree: &Tree,
        selected: Selected<'_>,
        control: &Control<'_>,
    ) -> Result<Vec<Group>> {
        let nodes = selected.values().flatten().map(|c| c.node);
        let locations = Projection::build(tree, nodes, control)?;
        let mut groups = Vec::new();
        for ((start, end, pattern, _), items) in selected {
            let mut captures = Vec::new();
            for c in items {
                control.check()?;
                captures.push(self.capture(&locations, c)?);
            }
            groups.push(Group {
                pattern,
                bytes: start..end,
                captures,
            });
        }
        Ok(groups)
    }
}
fn retain<'a>(
    selected: &mut Selected<'a>,
    key: Order,
    captures: &[QueryCapture<'a>],
    limit: usize,
    budget: usize,
    retained: &mut usize,
) -> Result<()> {
    if selected.len() == limit {
        if selected.keys().next_back().is_none_or(|last| *last <= key) {
            return Ok(());
        }
        if let Some((_, removed)) = selected.pop_last() {
            *retained -= removed.len();
        }
    }
    *retained += captures.len();
    if *retained > budget {
        return Err(invalid("native query capture budget exceeded"));
    }
    selected.insert(key, captures.to_vec());
    Ok(())
}
