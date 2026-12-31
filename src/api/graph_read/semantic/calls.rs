use super::*;
use edges::Walk;
use serde_json::Value;

pub(crate) fn calls(
    s: &SyntaxSnapshot,
    target: SemanticTarget<'_>,
    depth: usize,
    limit: usize,
    max: usize,
) -> Result<Value> {
    let mut request = Request::new(s, max);
    let mut walk = Walk {
        depth,
        limit,
        ..Walk::default()
    };
    if let Some(file) = request.load(target.path())? {
        let i = file.select(target)?;
        let name = file
            .function_name(i)
            .ok_or_else(|| NativeError::InvalidInput("select a function declaration".into()))?;
        let resolution = file.lookup(name, &mut request)?;
        if let Some(hit) = resolution.definition {
            walk.enqueue(hit, 1);
        } else {
            walk.issue(file.site(i), resolution.reason("unproven_function"));
        }
    } else {
        walk.issues.push(serde_json::json!({"reason":"budget"}));
    }
    walk.run(&mut request)?;
    Ok(walk.finish(request.examined))
}
