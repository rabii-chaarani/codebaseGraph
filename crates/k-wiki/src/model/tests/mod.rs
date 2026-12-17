use super::*;

#[test]
fn public_projection_round_trips_deterministically() {
    let mut projection = WikiProjection::new("fixed", Some("abc123".into()));
    projection.bundles.push(Bundle {
        id: "zeta".into(),
        concepts: vec![Concept {
            id: "concept".into(),
            bundle_id: "zeta".into(),
            source_path: "concept.md".into(),
            concept_type: "decision".into(),
            tags: vec!["rust".into(), "architecture".into(), "rust".into()],
            ..Concept::default()
        }],
        ..Bundle::default()
    });
    projection.normalize();

    let first = serde_json::to_vec_pretty(&projection).expect("serialize projection");
    let decoded: WikiProjection = serde_json::from_slice(&first).expect("deserialize projection");
    let second = serde_json::to_vec_pretty(&decoded).expect("serialize projection again");

    assert_eq!(first, second);
    assert_eq!(
        decoded.bundles[0].concepts[0].tags,
        ["architecture", "rust"]
    );
}

#[test]
fn diagnostic_serialization_never_requires_absolute_paths() {
    let diagnostic = Diagnostic::error(
        "invalid_frontmatter",
        "concepts/example.md",
        Some(3),
        "frontmatter is invalid",
    );
    let json = serde_json::to_string(&diagnostic).expect("serialize diagnostic");

    assert!(json.contains("concepts/example.md"));
    assert!(!json.contains(std::path::MAIN_SEPARATOR_STR.repeat(2).as_str()));
}
#[test]
fn distinct_values_sort_and_normalize_idempotently() {
    let mut values = vec!["β", "a", "a", "β"];
    super::normalize::sort_unique(&mut values);
    assert_eq!(values, ["a", "β"]);
    super::normalize::sort_unique(&mut values);
    assert_eq!(values, ["a", "β"]);
}
