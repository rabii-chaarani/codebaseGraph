use crate::support::unique_temp_dir;
use std::fs;
pub(super) fn create() -> Result<std::path::PathBuf, String> {
    let temp = unique_temp_dir("k_wiki_smoke")?;
    let bundle = temp.join("bundle");
    let concepts = bundle.join("concepts");
    fs::create_dir_all(&concepts).map_err(|error| error.to_string())?;
    fs::write(
        bundle.join("index.md"),
        "---\nokf_version: \"0.1\"\ntitle: Smoke Bundle\n---\n# Smoke Bundle\n",
    )
    .map_err(|error| error.to_string())?;
    fs::write(
        concepts.join("welcome.md"),
        "---\ntype: guide\ntitle: Welcome\ndescription: Packaged wiki smoke fixture.\ntags: [smoke]\n---\n# Welcome\n\nPackaged wiki smoke.\n",
    )
    .map_err(|error| error.to_string())?;
    let repo_root = temp.join("repo");
    let knowledge_root = repo_root.join("knowledge");
    fs::create_dir_all(&knowledge_root).map_err(|error| error.to_string())?;
    fs::write(
        knowledge_root.join("index.md"),
        "---\nokf_version: \"0.1\"\ntitle: Repo Knowledge\n---\n# Repo Knowledge\n",
    )
    .map_err(|error| error.to_string())?;
    Ok(temp)
}
