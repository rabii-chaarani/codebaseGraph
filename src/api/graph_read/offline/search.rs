use super::*;

/// Literal, case-sensitive filters. Keyword ranks leaf previews by match
/// quality. Label, path and grammar kind are exact restrictions.
#[derive(Default, Clone, Copy)]
pub struct SyntaxSearch<'a> {
    pub keyword: Option<&'a str>,
    pub label: Option<&'a str>,
    pub kind: Option<&'a str>,
    pub path: Option<&'a str>,
}
impl SyntaxSearch<'_> {
    fn candidates(self, snapshot: &SyntaxSnapshot) -> Box<dyn Iterator<Item = &str> + '_> {
        match self.kind {
            Some(kind) => Box::new(snapshot.paths_for_kind(kind).into_iter()),
            None => Box::new(snapshot.paths()),
        }
    }
    fn validate(self) -> Result<()> {
        let filters = [self.keyword, self.label, self.kind, self.path];
        if filters.iter().all(Option::is_none)
            || filters.iter().flatten().any(|s| s.trim().is_empty())
        {
            return Err(NativeError::InvalidInput(
                "provide nonblank syntax filters".into(),
            ));
        }
        Ok(())
    }
    fn rank(self, kind: &str, label: Option<&str>) -> Option<usize> {
        if self.kind.is_some_and(|k| k != kind) || self.label.is_some_and(|l| Some(l) != label) {
            return None;
        }
        let Some(term) = self.keyword else {
            return Some(0);
        };
        match label? {
            text if text == term => Some(0),
            text if text.starts_with(term) => Some(1),
            text if text.contains(term) => Some(2),
            _ => None,
        }
    }
}

/// Search in path and preorder within each match class. Continue validating
/// selected documents after filling the bounded result buckets.
pub fn syntax_search(
    snapshot: &SyntaxSnapshot,
    query: SyntaxSearch<'_>,
    limit: usize,
) -> Result<SyntaxResults> {
    check_limit(limit)?;
    query.validate()?;
    let mut buckets: [Vec<SyntaxHit>; 3] = Default::default();
    let mut matched = 0;
    let paths = query.candidates(snapshot);
    for path in paths.filter(|p| query.path.is_none_or(|target| target == *p)) {
        crate::api::cancel::check().map_err(NativeError::InvalidInput)?;
        let doc = Document::open(snapshot, path)?;
        for (i, node) in doc.tree.tree.nodes.iter().enumerate() {
            if let Some(rank) = query.rank(node.kind, node.preview.as_deref()) {
                matched += 1;
                if buckets[rank].len() < limit {
                    buckets[rank].push(doc.hit(i));
                }
            }
        }
    }
    Ok(SyntaxResults {
        nodes: buckets.into_iter().flatten().take(limit).collect(),
        truncated: matched > limit,
    })
}
