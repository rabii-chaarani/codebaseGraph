use super::*;
fn bundle_frontmatter(request: &CreateBundleRequest) -> BTreeMap<String, YamlValue> {
    let mut frontmatter = BTreeMap::new();
    frontmatter.insert(
        "okf_version".into(),
        YamlValue::String(request.okf_version.clone()),
    );
    if let Some(title) = request
        .title
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        frontmatter.insert("title".into(), YamlValue::String(title.clone()));
    }
    frontmatter
}

impl<V, R> AuthoringService<V, R>
where
    V: AuthoringValidator,
    R: RefreshNotifier,
{
    pub(super) fn write_index(
        &self,
        request: &CreateBundleRequest,
        target_root: &Path,
        bundle_path: &str,
    ) -> Result<String, AuthoringError> {
        let index_frontmatter = bundle_frontmatter(request);
        let index_content = render_document(
            &index_frontmatter,
            request.body_markdown.as_deref().unwrap_or_default(),
        )?;
        let index_path = target_root.join("index.md");

        self.validator.validate(ValidationTarget {
            kind: ValidationTargetKind::BundleIndex,
            bundle_id: &request.bundle_id,
            source_path: "index.md",
            content: &index_content,
        })?;

        fs::create_dir_all(target_root)
            .map_err(|error| AuthoringError::io("create bundle directory", bundle_path, error))?;

        let hash = write_atomically(&index_path, &index_content)?;
        Ok(hash)
    }
    pub(super) fn register(
        &self,
        request: &CreateBundleRequest,
        target_root: &Path,
        bundle_path: &str,
    ) -> Result<(), AuthoringError> {
        let configured_bundle = ResolvedBundleRoot {
            id: request.bundle_id.clone(),
            repository_id: request.repository_id.clone(),
            root_path: canonicalize_existing_directory(target_root, bundle_path)?,
            bundle_path: bundle_path.to_owned(),
        };
        self.bundles
            .write()
            .map_err(|_| AuthoringError::invalid_request("bundle registry is poisoned"))?
            .insert(configured_bundle.id.clone(), configured_bundle);
        Ok(())
    }
}
