use super::*;
use std::{collections::BTreeMap, rc::Rc};

// This map lives only for the duration of one leased operation. Repeated
// imports share a decoded tree but never waive deadline or cancellation.
pub(super) struct Request<'a> {
    pub snapshot: &'a SyntaxSnapshot,
    pub budget: Budget,
    pub examined: usize,
    pub files: BTreeMap<String, Rc<File<'a>>>,
    maximum: usize,
}

impl<'a> Request<'a> {
    pub fn new(snapshot: &'a SyntaxSnapshot, maximum: usize) -> Self {
        Self {
            snapshot,
            budget: Budget::new(),
            files: BTreeMap::new(),
            examined: 0,
            maximum,
        }
    }
    pub fn load(&mut self, path: &str) -> Result<Option<Rc<File<'a>>>> {
        check_cancel()?;
        if !self.budget.charge(0) {
            return Ok(None);
        }
        if let Some(file) = self.files.get(path) {
            return Ok(Some(file.clone()));
        }
        // Reuse must precede this guard so that a cycle at the cap is still visible.
        // Do not decode any new candidate once the requested cap has been reached.
        if self.files.len() >= self.maximum {
            return Ok(None);
        }
        // Decode only after path admission, using the original lease.
        let file = Rc::new(File::open(self.snapshot, path)?);
        // Count a decoded tree even when its retained size exceeds the cap.
        self.examined += 1;
        // The shared budget accounts for each retained tree exactly once.
        // A failed admission drops the temporary decoded file immediately.
        if !self.budget.accepts(&file.nodes)? {
            return Ok(None);
        }
        // Rc lets an active caller keep its tree while resolving a new import.
        self.files.insert(path.into(), file.clone());
        Ok(Some(file))
    }
}
