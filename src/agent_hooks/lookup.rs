use super::*;

pub(super) fn health(
    session: &CoordinatorCodebaseGraphApi,
    root: &Path,
    deadline: Instant,
) -> Result<String, String> {
    let health = call_session_with_budget(session, root, "health", json!({}), deadline)?;
    let health_text = health_summary(&health);
    let mut context = format!(
        "Repository: {}\nGraph health: {}",
        root.display(),
        health_text
    );
    if let Some(advisory) = freshness_advisory(&health) {
        context.push('\n');
        context.push_str(&advisory);
    }

    Ok(context)
}
pub(super) fn search(
    session: &CoordinatorCodebaseGraphApi,
    root: &Path,
    deadline: Instant,
    prompt: &str,
) -> Result<Value, String> {
    call_session_with_budget(session, root, "search", search_arguments(prompt), deadline)
}

fn search_arguments(prompt: &str) -> Value {
    json!({"query":prompt,"limit":5})
}
#[test]
fn syntax_adapter_search_is_bounded_and_literal() {
    let prompt = "x (λ)";
    assert_eq!(search_arguments(prompt), json!({"query":prompt, "limit":5}));
}
