use super::*;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyntaxRelation {
    Current,
    Parent,
    Ancestors,
    Children,
    Siblings,
}

impl Document<'_> {
    fn related(&self, i: usize, relation: SyntaxRelation) -> Box<dyn Iterator<Item = usize> + '_> {
        let nodes = &self.tree.tree.nodes;
        let parent = nodes[i].parent;
        match relation {
            SyntaxRelation::Current => Box::new(std::iter::once(i)),
            SyntaxRelation::Parent => Box::new(parent.into_iter()),
            SyntaxRelation::Ancestors => {
                Box::new(std::iter::successors(parent, |&p| nodes[p].parent))
            }
            SyntaxRelation::Children => Box::new(self.children(i)),
            SyntaxRelation::Siblings => Box::new(
                parent
                    .into_iter()
                    .flat_map(|p| self.children(p))
                    .filter(move |&s| s != i),
            ),
        }
    }
}

/// Validate the complete node identity before following any relation.
/// Ancestors are nearest first. Siblings exclude the target.
pub fn syntax_context(
    snapshot: &SyntaxSnapshot,
    id: &SyntaxNodeId,
    relation: SyntaxRelation,
    limit: usize,
) -> Result<SyntaxResults> {
    check_limit(limit)?;
    let doc = Document::open(snapshot, &id.path)?;
    if doc.key != id.tree_key || id.ordinal >= doc.tree.tree.nodes.len() {
        return Err(NativeError::InvalidInput(
            "invalid or stale syntax node".into(),
        ));
    }
    let mut related = doc.related(id.ordinal, relation);
    let nodes = related.by_ref().take(limit).map(|i| doc.hit(i)).collect();
    Ok(SyntaxResults {
        nodes,
        truncated: related.next().is_some(),
    })
}

/// Deepest named node whose half-open range contains this UTF-8 byte.
pub fn syntax_enclosing(
    snapshot: &SyntaxSnapshot,
    path: &str,
    byte: usize,
) -> Result<Option<SyntaxHit>> {
    let doc = Document::open(snapshot, path)?;
    if byte > doc.tree.source_len {
        return Err(NativeError::InvalidInput(
            "byte exceeds indexed source length".into(),
        ));
    }
    Ok(doc
        .tree
        .tree
        .nodes
        .iter()
        .rposition(|n| n.bytes.contains(&byte))
        .map(|i| doc.hit(i)))
}
