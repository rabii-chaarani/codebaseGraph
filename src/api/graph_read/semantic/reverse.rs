use super::*;
use edges::Walk;
use serde_json::{json, Value};

#[derive(Default)]
pub(super) struct Reverse<'a> {
    pub(super) truncated: bool,
    pub scope: &'a str,
    pub calls: bool,
    pub walk: Walk,
    pub references: Vec<Value>,
}

// The selected declaration may be outside scope. It and any module
// used to prove a reference still consume the same file budget.
pub(crate) fn reverse(
    s: &SyntaxSnapshot,
    target: SemanticTarget<'_>,
    scope: &str,
    operation: &str,
    depth: usize,
    limit: usize,
    max: usize,
) -> Result<Value> {
    let mut request = Request::new(s, max);
    let walk = Walk {
        depth,
        limit,
        ..Walk::default()
    };
    let mut query = Reverse {
        scope,
        calls: operation != "references",
        walk,
        ..Reverse::default()
    };
    if let Some(file) = request.load(target.path())? {
        let i = file.select(target)?;
        query.start(&file, i, &mut request)?;
        query.search(&mut request)?;
    } else {
        query.walk.issues.push(json!({"reason":"budget"}));
    }
    Ok(query.summary(request.examined, operation))
}
impl Reverse<'_> {
    pub(super) fn finish(self, count: usize) -> Value {
        // References and call edges share coverage metadata but use distinct payloads.
        let mut result = self.walk.finish(count);
        // Truncation and uncertain bindings are independent coverage gaps.
        // Preserve every actual issue inside the same combined output cap.
        result["truncated"] = json!(self.truncated);
        if self.truncated {
            result["complete"] = json!(false);
        }
        if !self.calls {
            result.as_object_mut().unwrap().remove("edges");
            result["references"] = Value::Array(self.references);
        }
        result
    }
}
