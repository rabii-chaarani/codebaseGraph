use super::*;
pub(super) fn plan(
    schema: &serde_json::Value,
    options: &GraphSearchRequest,
) -> Result<(Vec<String>, usize), String> {
    let (relations, depth_limit) = if options.layer == "syntax" {
        (syntax_context_relations(), options.max_depth.unwrap_or(1))
    } else {
        let profile = schema
            .get("context_profiles")
            .and_then(|profiles| profiles.get(&options.profile))
            .ok_or_else(|| format!("Unknown context profile: {}", options.profile))?;
        let semantic_relations = profile
            .get("relations")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| format!("Context profile {} has no relations", options.profile))?;
        (
            context_relations(options, semantic_relations),
            options.max_depth.unwrap_or_else(|| {
                profile
                    .get("max_depth")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(1) as usize
            }),
        )
    };
    Ok((relations, depth_limit))
}
