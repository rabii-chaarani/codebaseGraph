use crate::ci;
use std::path::Path;
mod manifest;
mod size;

pub(crate) use manifest::{cargo_version, dependency_version};
#[cfg(test)]
pub(crate) use size::CRATES_IO_PACKAGE_LIMIT_BYTES;
pub(crate) use size::{validate_crate_size, verify_crate_size};

pub(crate) fn release_version() -> Result<String, String> {
    let root = cargo_version(Path::new("Cargo.toml"))?;
    let wiki = cargo_version(Path::new("crates/k-wiki/Cargo.toml"))?;
    let dependency = dependency_version(Path::new("crates/k-wiki/Cargo.toml"), "codebase-graph")?;
    if root != wiki || root != dependency {
        return Err(format!(
            "release versions are not aligned: root={root}, k-wiki={wiki}, dependency={dependency}"
        ));
    }
    Ok(root)
}

pub(crate) use ci::validate_release_tag as release_version_from_tag;

pub(crate) fn verify_release_version(tag: &str) -> Result<(), String> {
    let expected = release_version_from_tag(tag)?;
    let candidate = ci::validate_release_candidate(Path::new("."), Some(&expected))?;
    println!("{}", candidate.version);
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn dependency_version_skips_incomplete_entries_and_other_dependencies() {
        let input = r#"
            other = { version = "3.0.0" }
            graph = { path = ".." }
            graph = { version = "4.0.1", path = ".." }
        "#;
        assert_eq!(
            super::manifest::dependency_in(input, "graph"),
            Some("4.0.1")
        );
        assert_eq!(super::manifest::dependency_in(input, "missing"), None);
    }
}
