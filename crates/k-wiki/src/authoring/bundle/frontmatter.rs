use super::*;
pub(super) fn inherited(mut existing: BTreeMap<String, YamlValue>) -> BTreeMap<String, YamlValue> {
    let known_keys: BTreeSet<&str> = BTreeSet::from([
        "type",
        "title",
        "description",
        "resource",
        "tags",
        "timestamp",
    ]);

    existing.retain(|k, _| !known_keys.contains(k.as_str()));
    existing
}
pub(super) fn serialize_frontmatter(
    frontmatter: PageFrontmatter,
    existing: BTreeMap<String, YamlValue>,
) -> Result<BTreeMap<String, YamlValue>, AuthoringError> {
    if frontmatter.concept_type.trim().is_empty() {
        return Err(AuthoringError::invalid_frontmatter(
            "frontmatter `type` must not be blank",
        ));
    }

    let mut merged = inherited(existing);
    merged.extend(frontmatter.extensions);
    merged.insert("type".into(), YamlValue::String(frontmatter.concept_type));
    insert_strings(
        &mut merged,
        [
            ("title", frontmatter.title),
            ("description", frontmatter.description),
            ("resource", frontmatter.resource),
            ("timestamp", frontmatter.timestamp),
        ],
    );
    if !frontmatter.tags.is_empty() {
        let tags = frontmatter.tags;
        let tags = tags.into_iter().map(YamlValue::String).collect();
        merged.insert("tags".into(), YamlValue::Sequence(tags));
    }
    Ok(merged)
}
fn insert_strings(merged: &mut BTreeMap<String, YamlValue>, fields: [(&str, Option<String>); 4]) {
    for (key, value) in fields {
        if let Some(value) = value.filter(|s| !s.trim().is_empty()) {
            merged.insert(key.into(), YamlValue::String(value));
        }
    }
}
