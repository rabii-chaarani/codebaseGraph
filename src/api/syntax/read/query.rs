use super::*;
pub(super) fn query(s: &SyntaxSnapshot, root: &Path, a: &Value, limit: usize) -> Result<Value> {
    let language = string(a, "language")?;
    let token = cancel::current();
    let request = SyntaxQuery {
        language,
        fingerprint: syntax_fingerprint(language)?,
        query: string(a, "query")?,
        path: a["path"].as_str(),
        limit,
        deadline: Instant::now() + Duration::from_secs(30),
        cancelled: &token,
    };
    let mut session = SyntaxQuerySession::new(s, root, 0).map_err(failure)?;
    Ok(json!(session.execute(request).map_err(failure)?))
}
