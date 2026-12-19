mod rules;
mod scope;
pub(super) use scope::shared;
mod scan;
use proc_macro2::TokenStream;
use std::{fs, path::Path};

pub(super) fn check(issues: &mut Vec<String>) {
    for path in super::files_under(Path::new("src/storage")) {
        if !shared(&path) {
            continue;
        }
        let result = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|source| violates(&source));
        match result {
            Ok(false) => {}
            Ok(true) => issues.push(format!(
                "FAIL: {} must use native_lock for platform operations",
                path.display()
            )),
            Err(e) => issues.push(format!("FAIL: cannot inspect {}: {e}", path.display())),
        }
    }
}

pub(super) fn violates(source: &str) -> Result<bool, String> {
    source
        .parse::<TokenStream>()
        .map(scan::forbidden)
        .map_err(|e| e.to_string())
}
