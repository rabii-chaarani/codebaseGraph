use super::*;

pub(super) fn check_confirmations(confirmations: &BTreeSet<String>, issues: &mut Vec<String>) {
    for flag in CONFIRMATIONS {
        if !confirmations.contains(*flag) {
            issues.push(format!("FAIL: external-confirmation-missing: production release requires --confirm {flag}."));
        }
    }
}
pub(super) fn finish(issues: Vec<String>) -> Result<(), String> {
    if issues.is_empty() {
        println!("release gate passed");
        Ok(())
    } else {
        for issue in &issues {
            eprintln!("{issue}");
        }
        Err("release gate failed".to_string())
    }
}
