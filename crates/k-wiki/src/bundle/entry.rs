use super::*;
pub(super) fn visit(bundle: &mut LoadedBundle, entry: walkdir::DirEntry) -> Result<(), Diagnostic> {
    let root = &bundle.root_path;
    if entry.path() == root || entry.file_type().is_dir() {
        return Ok(());
    }
    let Ok(relative) = entry.path().strip_prefix(root) else {
        return Ok(());
    };
    let source_path = path_to_source_path(relative);
    check_symlink(root, &entry, &source_path)?;
    if entry.path().extension().and_then(|ext| ext.to_str()) != Some("md") {
        return Ok(());
    }
    let content = read_markdown(root, entry.path(), &source_path)?;
    let entry = parse_markdown_entry(&source_path, &content, &mut bundle.diagnostics);
    if entry.is_root_index() {
        if let Some(frontmatter) = entry.frontmatter() {
            bundle.okf_version = frontmatter.fields.okf_version.clone();
            bundle.title = frontmatter.fields.title.clone();
        }
    }
    bundle.entries.push(entry);
    Ok(())
}
