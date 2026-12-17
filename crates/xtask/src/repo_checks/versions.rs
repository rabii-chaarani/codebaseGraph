use super::*;

pub(super) fn check_release_version_sync(issues: &mut Vec<String>) {
    let Some(root) = read("Cargo.toml", "root", issues) else {
        return;
    };
    let Some(wiki) = read("crates/k-wiki/Cargo.toml", "k-wiki", issues) else {
        return;
    };
    if root != wiki {
        issues.push(format!(
            "FAIL: release-version-divergence: root Cargo.toml version {root} does not match crates/k-wiki/Cargo.toml version {wiki}."
        ));
    }
    match dependency_version(Path::new("crates/k-wiki/Cargo.toml"), "codebase-graph") {
        Ok(version) if version != root => issues.push(format!(
            "FAIL: release-version-divergence: crates/k-wiki/Cargo.toml depends on codebase-graph {version} but root Cargo.toml is {root}."
        )),
        Ok(_) => {}
        Err(error) => issues.push(format!(
            "FAIL: cargo-version-missing: could not read crates/k-wiki dependency version: {error}."
        )),
    }
}

fn read(path: &str, name: &str, issues: &mut Vec<String>) -> Option<String> {
    match cargo_version(Path::new(path)) {
        Ok(version) => Some(version),
        Err(error) => {
            issues.push(format!(
                "FAIL: cargo-version-missing: could not read {name} version: {error}."
            ));
            None
        }
    }
}
