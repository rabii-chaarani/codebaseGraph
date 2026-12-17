mod diff;
use crate::error::NativeError;
use crate::hash;
use crate::profiles::ProfileSet;
use crate::protocol::{
    LanguageProfile, ManifestDiff, NativeSyntaxMaterializationRequest, SourceSnapshot,
};
use crate::source_selection::SourceSelection;
use diff::{compute_diff, requires_full_source_rebuild};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const SOURCE_SNAPSHOT_ATTEMPTS: usize = 3;
const SOURCE_SNAPSHOT_DIRECTORY: &str = "source-snapshots";

pub(crate) struct SourceScan {
    pub(crate) input: NativeSyntaxMaterializationRequest,
    pub(crate) profiles: Vec<LanguageProfile>,
    pub(crate) snapshots: BTreeMap<String, SourceSnapshot>,
    pub(crate) supported: BTreeMap<String, SourceSnapshot>,
    pub(crate) diagnostics: Vec<String>,
    pub(crate) diff: ManifestDiff,
}

pub(crate) fn scan_sources(
    request: &NativeSyntaxMaterializationRequest,
) -> Result<SourceScan, NativeError> {
    request.validate_execution_options()?;
    validate_profile_grammar_versions(&request.profiles)?;
    let source_root = PathBuf::from(&request.source_root);
    let profiles = ProfileSet::new(&request.profiles);
    let excluded_parts = request
        .excluded_parts
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let selection = SourceSelection::new(
        &excluded_parts,
        &request.include_patterns,
        &request.exclude_patterns,
        &request.ignore_patterns,
    );
    let full_rebuild = requires_full_source_rebuild(request);
    let mut snapshots = BTreeMap::new();
    let mut supported = BTreeMap::new();
    let mut diagnostics = Vec::new();

    let walker = WalkDir::new(&source_root)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| {
            if entry.path() == source_root || !entry.file_type().is_dir() {
                return true;
            }
            relative_path(entry.path(), &source_root)
                .map(|relative| selection.should_descend(&relative))
                .unwrap_or(false)
        });
    for entry in walker {
        let entry = entry.map_err(|error| NativeError::InvalidInput(error.to_string()))?;
        let path = entry.path();
        if path == source_root {
            continue;
        }
        if !entry.file_type().is_file() {
            continue;
        }
        let relative_path = relative_path(path, &source_root)?;
        if !selection.includes_file(&relative_path) {
            diagnostics.push(format!("Ignored file: {relative_path}"));
            continue;
        }
        let language = profiles.language_for_path(path);
        let content_hash = if language.is_some() {
            hash::sha256_file(path).map_err(|error| {
                if error.kind() == std::io::ErrorKind::NotFound {
                    NativeError::SourceChanged {
                        path: relative_path.clone(),
                    }
                } else {
                    NativeError::Io(error)
                }
            })?
        } else {
            String::new()
        };
        if language.is_none() {
            diagnostics.push(format!("Skipped unsupported file: {relative_path}"));
        }
        let byte_len = if language.is_some() {
            fs::metadata(path)
                .map_err(|error| {
                    if error.kind() == std::io::ErrorKind::NotFound {
                        NativeError::SourceChanged {
                            path: relative_path.clone(),
                        }
                    } else {
                        NativeError::Io(error)
                    }
                })?
                .len()
        } else {
            0
        };
        let snapshot = SourceSnapshot {
            path: relative_path.clone(),
            absolute_path: path.to_string_lossy().to_string(),
            content_hash,
            language,
            byte_len,
            source: None,
        };
        if snapshot.language.is_some() {
            supported.insert(relative_path.clone(), snapshot.clone());
        }
        snapshots.insert(relative_path, snapshot);
    }

    let diff = compute_diff(request, &supported, full_rebuild);
    let rebuild_paths = diff.rebuild_paths().into_iter().collect::<BTreeSet<_>>();
    spool_supported_snapshots(request, &mut snapshots, &mut supported, &rebuild_paths)?;
    let selected_languages = supported
        .values()
        .filter_map(|snapshot| snapshot.language.clone())
        .collect::<BTreeSet<_>>();
    Ok(SourceScan {
        input: request.clone(),
        profiles: profiles.selected_profiles(&selected_languages),
        snapshots,
        supported,
        diagnostics,
        diff,
    })
}

fn spool_supported_snapshots(
    request: &NativeSyntaxMaterializationRequest,
    snapshots: &mut BTreeMap<String, SourceSnapshot>,
    supported: &mut BTreeMap<String, SourceSnapshot>,
    required_paths: &BTreeSet<String>,
) -> Result<(), NativeError> {
    if required_paths.is_empty() {
        return Ok(());
    }

    let snapshot_root = Path::new(&request.staging_dir).join(SOURCE_SNAPSHOT_DIRECTORY);
    create_snapshot_directory(&snapshot_root)?;
    for snapshot in supported.values_mut() {
        if !required_paths.contains(&snapshot.path) {
            continue;
        }
        let source_path = PathBuf::from(&snapshot.absolute_path);
        let (snapshot_path, byte_len) = spool_stable_source(
            &source_path,
            &snapshot_root,
            &snapshot.path,
            &snapshot.content_hash,
        )?;
        snapshot.absolute_path = snapshot_path.to_string_lossy().into_owned();
        snapshot.byte_len = byte_len;
        snapshots.insert(snapshot.path.clone(), snapshot.clone());
    }
    Ok(())
}

fn create_snapshot_directory(path: &Path) -> Result<(), NativeError> {
    if let Ok(Some(created)) =
        crate::storage::maintenance::lifecycle::controls::WorkspaceCreatedDirectory::create_new(
            path,
        )
    {
        let _ = crate::storage::maintenance::lifecycle::origin::record_created_workspace_directory(
            &created,
        );
        return Ok(());
    }
    Ok(fs::create_dir_all(path)?)
}

fn copy_snapshot(
    source: &Path,
    temporary: &Path,
    final_path: &Path,
) -> std::io::Result<(
    u64,
    Option<crate::storage::maintenance::lifecycle::controls::WorkspaceControlFile>,
    String,
)> {
    use crate::process_lifecycle::FreshLifecycleFile;
    use crate::storage::maintenance::lifecycle::controls::WorkspaceControlFile;
    // Only the actual exclusive creator may bind this temporary inode and its
    // intended publication name. Existing caller-owned paths are not adopted.
    if let Ok(fresh) = FreshLifecycleFile::create(temporary) {
        let mut output = WorkspaceControlFile::from_created(fresh, final_path);
        if let Some(tracked) = output.tracking() {
            let _ =
                crate::storage::maintenance::lifecycle::origin::record_created_workspace_control(
                    tracked,
                );
        }
        struct HashingWriter<'a> {
            output: &'a mut WorkspaceControlFile,
            hash: Sha256,
        }
        impl std::io::Write for HashingWriter<'_> {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                let count = std::io::Write::write(self.output, bytes)?;
                self.hash.update(&bytes[..count]);
                Ok(count)
            }
            fn flush(&mut self) -> std::io::Result<()> {
                std::io::Write::flush(self.output)
            }
        }
        let mut writer = HashingWriter {
            output: &mut output,
            hash: Sha256::new(),
        };
        let length = std::io::copy(&mut fs::File::open(source)?, &mut writer)?;
        let copied_hash = format!("{:x}", writer.hash.finalize());
        return Ok((length, Some(output), copied_hash));
    }
    let length = fs::copy(source, temporary)?;
    Ok((length, None, hash::sha256_file(temporary)?))
}

fn spool_stable_source(
    source_path: &Path,
    snapshot_root: &Path,
    relative_path: &str,
    expected_hash: &str,
) -> Result<(PathBuf, u64), NativeError> {
    let partition_id = hash::partition_id(relative_path);
    let shard = snapshot_root.join(&partition_id[..2]);
    create_snapshot_directory(&shard)?;
    let mut last_error = None;
    let mut source_changed = false;

    for attempt in 0..SOURCE_SNAPSHOT_ATTEMPTS {
        let temporary_path = shard.join(format!(
            ".{partition_id}.{}.{}.snapshot",
            std::process::id(),
            attempt
        ));
        let final_path = shard.join(format!("{partition_id}-{expected_hash}.snapshot"));
        match copy_snapshot(source_path, &temporary_path, &final_path) {
            Ok((byte_len, output, copied_hash)) => {
                let current_hash = match hash::sha256_file(source_path) {
                    Ok(value) => value,
                    Err(error) => {
                        last_error = Some(error.to_string());
                        if error.kind() == std::io::ErrorKind::NotFound {
                            source_changed = true;
                        }
                        drop(output);
                        let _ = fs::remove_file(&temporary_path);
                        continue;
                    }
                };
                if copied_hash != expected_hash || current_hash != expected_hash {
                    source_changed = true;
                    last_error =
                        Some("source changed after its scan metadata was captured".to_string());
                    drop(output);
                    let _ = fs::remove_file(&temporary_path);
                    continue;
                }

                if final_path.exists() {
                    let existing_hash = hash::sha256_file(&final_path)?;
                    if existing_hash == copied_hash {
                        drop(output);
                        let _ = fs::remove_file(&temporary_path);
                        return Ok((final_path, byte_len));
                    }
                    return Err(NativeError::InvalidInput(format!(
                        "source snapshot collision for {relative_path}"
                    )));
                }
                if let Some(output) = output {
                    output.publish_recorded(&final_path)?;
                } else {
                    fs::rename(&temporary_path, &final_path)?;
                }
                return Ok((final_path, byte_len));
            }
            Err(error) => {
                last_error = Some(error.to_string());
                if error.kind() == std::io::ErrorKind::NotFound {
                    source_changed = true;
                }
                let _ = fs::remove_file(&temporary_path);
            }
        }
    }

    if source_changed {
        return Err(NativeError::SourceChanged {
            path: relative_path.to_string(),
        });
    }
    Err(NativeError::InvalidInput(format!(
        "source remained unstable after {SOURCE_SNAPSHOT_ATTEMPTS} snapshot attempts: {relative_path}: {}",
        last_error.unwrap_or_else(|| "unknown snapshot failure".to_string())
    )))
}

pub(crate) fn spool_snapshot_for_build(
    request: &NativeSyntaxMaterializationRequest,
    snapshot: &SourceSnapshot,
) -> Result<SourceSnapshot, NativeError> {
    let snapshot_root = Path::new(&request.staging_dir).join(SOURCE_SNAPSHOT_DIRECTORY);
    let current_path = PathBuf::from(&snapshot.absolute_path);
    if current_path.starts_with(&snapshot_root) {
        return Ok(snapshot.clone());
    }
    create_snapshot_directory(&snapshot_root)?;
    let (snapshot_path, byte_len) = spool_stable_source(
        &current_path,
        &snapshot_root,
        &snapshot.path,
        &snapshot.content_hash,
    )?;
    let mut spooled = snapshot.clone();
    spooled.absolute_path = snapshot_path.to_string_lossy().into_owned();
    spooled.byte_len = byte_len;
    Ok(spooled)
}

fn validate_profile_grammar_versions(profiles: &[LanguageProfile]) -> Result<(), NativeError> {
    for profile in profiles {
        if profile.grammar_version.trim().is_empty() {
            return Err(NativeError::InvalidInput(format!(
                "language profile {} requires grammar_version",
                profile.language
            )));
        }
    }
    Ok(())
}

fn relative_path(path: &Path, source_root: &Path) -> Result<String, NativeError> {
    Ok(path
        .strip_prefix(source_root)
        .map_err(|error| NativeError::InvalidInput(error.to_string()))?
        .to_string_lossy()
        .replace('\\', "/"))
}

#[cfg(test)]
mod tests;
