use super::{dictionary::Writer, *};

pub(super) fn payload(source: &str, tree: &NamedTree, key: [u8; 32]) -> Result<Vec<u8>> {
    let mut out = Writer::default();
    let mut budget = budget::Budget::new();
    let lines = source.bytes().filter(|&b| b == b'\n').count() + 1;
    budget.charge::<usize>(lines)?;
    budget.charge::<NamedNode>(tree.nodes.len())?;
    budget.charge::<topology::Branch>(tree.nodes.len())?;
    budget.charge::<MissingToken>(tree.missing_tokens.len())?;
    out.number(source.len())?;
    out.number(lines)?;
    let mut last = 0;
    for (i, _) in source.match_indices('\n') {
        out.number(i + 1 - last)?;
        last = i + 1;
    }
    nodes(&mut out, tree, &mut budget)?;
    diagnostics(&mut out, tree)?;
    out.finish(key, budget)
}

fn nodes<'a>(out: &mut Writer<'a>, tree: &'a NamedTree, budget: &mut budget::Budget) -> Result<()> {
    out.number(tree.nodes.len())?;
    let mut children = vec![0; tree.nodes.len()];
    for parent in tree.nodes.iter().filter_map(|n| n.parent) {
        children[parent] += 1;
    }
    for (i, n) in tree.nodes.iter().enumerate() {
        let flags = n.missing as usize | ((n.error as usize) << 1) | ((n.has_error as usize) << 2);
        for value in [
            i - n.parent.unwrap_or(i),
            children[i],
            n.subtree_end - i,
            n.child_index,
            n.bytes.start,
            n.bytes.len(),
            flags,
        ] {
            out.number(value)?;
        }
        out.text(Some(n.kind))?;
        out.text(n.field)?;
        budget.charge::<u8>(n.preview.as_ref().map_or(0, String::len))?;
        out.text(n.preview.as_deref())?;
    }
    Ok(())
}

fn diagnostics(out: &mut Writer<'_>, tree: &NamedTree) -> Result<()> {
    out.number(tree.missing_tokens.len())?;
    for token in &tree.missing_tokens {
        out.number(token.parent)?;
        out.number(token.byte)?;
        out.number(token.child_index)?;
        out.text(Some(token.kind))?;
        out.text(token.field)?;
    }
    Ok(())
}
