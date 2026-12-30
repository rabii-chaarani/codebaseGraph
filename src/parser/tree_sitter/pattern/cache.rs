use super::*;
use serde::Serialize;
use std::collections::VecDeque;
use tree_sitter::{ParseOptions, Parser, Tree};

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct QueryCacheStats {
    /// Estimated retained bytes. The native library has no allocation-size API.
    pub bytes: usize,
    pub hits: usize,
    pub evictions: usize,
}

struct Entry {
    key: String,
    tree: Tree,
    charge: usize,
}
/// Scoped to one pinned snapshot. The D03 key also binds the compiled grammar.
pub(crate) struct Cache {
    entries: VecDeque<Entry>,
    budget: usize,
    pub stats: QueryCacheStats,
}
impl Cache {
    pub fn new(budget: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            budget,
            stats: QueryCacheStats::default(),
        }
    }
    pub fn tree(
        &mut self,
        key: &str,
        pattern: &Pattern,
        bytes: &[u8],
        control: &Control<'_>,
    ) -> Result<Tree> {
        control.check()?;
        if let Some(entry) = self.touch(key) {
            return Ok(entry);
        }
        let mut parser = Parser::new();
        parser
            .set_language(&pattern.language)
            .map_err(|e| invalid(&e.to_string()))?;
        let mut stop = |_: &tree_sitter::ParseState| control.stopped();
        let options = ParseOptions::new().progress_callback(&mut stop);
        let tree = parser.parse_with_options(
            &mut |offset, _| bytes.get(offset..).unwrap_or_default(),
            None,
            Some(options),
        );
        control.check()?;
        let tree = tree.ok_or_else(|| invalid("native parse failed"))?;
        self.insert(key, &tree, bytes.len());
        Ok(tree)
    }
    fn touch(&mut self, key: &str) -> Option<Tree> {
        let index = self.entries.iter().position(|e| e.key == key)?;
        let entry = self.entries.remove(index)?;
        let tree = entry.tree.clone();
        self.entries.push_back(entry);
        self.stats.hits += 1;
        Some(tree)
    }
    fn insert(&mut self, key: &str, tree: &Tree, len: usize) {
        let charge = tree
            .root_node()
            .descendant_count()
            .saturating_mul(256)
            .saturating_add(len)
            .saturating_add(4096);
        if charge > self.budget {
            return;
        }
        while self.stats.bytes > self.budget - charge {
            let Some(old) = self.entries.pop_front() else {
                return;
            };
            self.stats.bytes -= old.charge;
            self.stats.evictions += 1;
        }
        self.entries.push_back(Entry {
            key: key.into(),
            tree: tree.clone(),
            charge,
        });
        self.stats.bytes += charge;
    }
}
