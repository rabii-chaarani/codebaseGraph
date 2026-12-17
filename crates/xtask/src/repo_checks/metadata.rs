use super::*;

pub(super) fn check_cargo_metadata(issues: &mut Vec<String>) {
    let Ok(cargo) = fs::read_to_string("Cargo.toml") else {
        issues.push("FAIL: cargo-missing: root Cargo.toml is required.".to_string());
        return;
    };
    for required in [
        r#"name = "codebase-graph""#,
        r#"name = "codebase_graph""#,
        r#"name = "codebase-graph""#,
        r#"license = "MIT""#,
        r#"repository = "https://github.com/rabii-chaarani/codebaseGraph""#,
        r#"readme = "README.md""#,
    ] {
        if !cargo.contains(required) {
            issues.push(format!(
                "FAIL: cargo-metadata-incomplete: Cargo.toml must contain {required}."
            ));
        }
    }
    check_wiki(issues);
}
fn check_wiki(issues: &mut Vec<String>) {
    let wiki_manifest = Path::new("crates/k-wiki/Cargo.toml");
    match fs::read_to_string(wiki_manifest) {
        Ok(wiki) => {
            for required in [
                r#"name = "k-wiki""#,
                r#"name = "k_wiki""#,
                r#"name = "k-wiki""#,
                r#"license = "MIT""#,
            ] {
                if !wiki.contains(required) {
                    issues.push(format!(
                        "FAIL: cargo-metadata-incomplete: {} must contain {required}.",
                        wiki_manifest.display()
                    ));
                }
            }
        }
        Err(_) => issues.push(format!(
            "FAIL: cargo-missing: {} is required.",
            wiki_manifest.display()
        )),
    }
}
