use super::*;
#[test]
fn redaction_preserves_urls_and_punctuation() {
    assert_eq!(
        redaction::redact_absolute_paths("see https://example.test/a, /tmp/private; ok"),
        "see https://example.test/a, [redacted-path]; ok"
    );
}
