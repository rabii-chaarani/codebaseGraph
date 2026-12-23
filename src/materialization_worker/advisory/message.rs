pub(in crate::materialization_worker) fn is_diagnostic(message: &str) -> bool {
    message.starts_with("rebuild disk ")
        && message.len() <= 512
        && message.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
}

#[cfg(test)]
#[test]
fn progress_rejects_unrelated_multiline_and_unbounded_messages() {
    assert!(is_diagnostic("rebuild disk low space, phase=database"));
    assert!(!is_diagnostic("parser diagnostic"));
    assert!(!is_diagnostic("rebuild disk test\nspoof"));
    assert!(!is_diagnostic(&format!("rebuild disk {}", "x".repeat(512))));
}
