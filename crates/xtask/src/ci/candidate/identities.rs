use super::{
    super::{recognize_candidate_lock, recognize_manifest, recognize_toml, Span, TomlTarget},
    Blobs,
};

type Versions = Vec<(String, Span)>;

fn packages(blobs: &Blobs) -> Result<[Versions; 3], String> {
    let root_versions = recognize_toml(&blobs["Cargo.toml"], TomlTarget::Package, "codebase-graph")
        .map_err(|_| {
            "root Cargo.toml has unsupported or ambiguous generated metadata".to_string()
        })?;
    let wiki_versions = recognize_toml(
        &blobs["crates/k-wiki/Cargo.toml"],
        TomlTarget::Wiki,
        "k-wiki",
    )
    .map_err(|_| "k-wiki Cargo.toml has unsupported or ambiguous generated metadata".to_string())?;
    let xtask_versions = recognize_toml(
        &blobs["crates/xtask/Cargo.toml"],
        TomlTarget::Package,
        "xtask",
    )
    .map_err(|_| "xtask Cargo.toml has unsupported or ambiguous generated metadata".to_string())?;
    Ok([root_versions, wiki_versions, xtask_versions])
}

pub(super) fn collect(blobs: &Blobs) -> Result<Vec<(&'static str, String)>, String> {
    let [root_versions, wiki_versions, xtask_versions] = packages(blobs)?;
    let manifest = recognize_manifest(&blobs[".release-please-manifest.json"]).map_err(|_| {
        "release manifest has unsupported or ambiguous generated metadata".to_string()
    })?;
    let lock = recognize_candidate_lock(&blobs["Cargo.lock"])
        .map_err(|_| "Cargo.lock has unsupported or ambiguous workspace metadata".to_string())?;

    Ok(vec![
        ("root package", root_versions[0].0.clone()),
        ("k-wiki package", wiki_versions[0].0.clone()),
        (
            "k-wiki local codebase-graph dependency",
            wiki_versions[1].0.clone(),
        ),
        ("xtask package", xtask_versions[0].0.clone()),
        ("release manifest", manifest.0.clone()),
        ("workspace codebase-graph lock identity", lock[0].clone()),
        ("workspace k-wiki lock identity", lock[1].clone()),
        ("workspace xtask lock identity", lock[2].clone()),
    ])
}
