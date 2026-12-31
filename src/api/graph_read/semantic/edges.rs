use super::*;
use serde_json::{json, Value};
use std::collections::{BTreeSet, VecDeque};

#[derive(Default)]
pub(super) struct Walk {
    pub queue: VecDeque<(SyntaxHit, usize)>,
    pub(super) visited: BTreeSet<(String, usize)>,
    pub edges: Vec<Value>,
    pub issues: Vec<Value>,
    pub depth: usize,
    pub limit: usize,
}
impl Walk {
    // Breadth-first expansion visits the closest occurrence first. Keep an
    // edge for every call site, even when its target is already queued.
    pub fn enqueue(&mut self, hit: SyntaxHit, level: usize) {
        // The generation is fixed, so a path and ordinal identify one definition.
        // Tree keys alone could conflate identical files.
        let key = (hit.id.path.clone(), hit.id.ordinal);
        if level <= self.depth && self.visited.insert(key) {
            self.queue.push_back((hit, level));
        }
    }
    // Completeness is relative to the requested depth, never a whole-project claim.
    pub fn finish(self, count: usize) -> Value {
        json!({"files_examined":count,"complete":self.issues.is_empty(),"issues":self.issues,"edges":self.edges})
    }
    pub fn issue(&mut self, site: SyntaxNodeId, reason: &str) {
        self.issues.push(json!({"site":site,"reason":reason}));
    }
    pub fn edge(
        &mut self,
        caller: &SyntaxHit,
        site: SyntaxNodeId,
        callee: SyntaxHit,
        evidence: Option<&str>,
        level: usize,
    ) {
        // Record the caller and callee in lexical order for both traversal directions.
        self.edges.push(
            json!({"caller":caller,"site":site,"callee":callee,"evidence":evidence,"depth":level}),
        );
        self.enqueue(callee, level + 1);
    }
}

impl Resolution {
    pub(super) fn reason(&self, fallback: &'static str) -> &'static str {
        if self.status == Incomplete {
            "budget"
        } else {
            fallback
        }
    }
}
