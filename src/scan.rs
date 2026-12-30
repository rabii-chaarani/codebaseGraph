mod spool;
pub(crate) use spool::spool_snapshot_for_build;
use spool::spool_supported_snapshots;
mod diff;
mod discovery;
use crate::error::NativeError;

use crate::profiles::ProfileSet;
use crate::protocol::{
    LanguageProfile, ManifestDiff, NativeSyntaxMaterializationRequest, SourceSnapshot,
};

use diff::{compute_diff, requires_full_source_rebuild};

use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct SourceScan {
    pub(crate) input: NativeSyntaxMaterializationRequest,
    pub(crate) profiles: Vec<LanguageProfile>,
    pub(crate) snapshots: BTreeMap<String, SourceSnapshot>,
    pub(crate) supported: BTreeMap<String, SourceSnapshot>,
    pub(crate) diagnostics: Vec<String>,
    pub(crate) diff: ManifestDiff,
}

mod refresh;
pub(crate) use refresh::refresh_diff;

pub(crate) fn scan_sources(
    request: &NativeSyntaxMaterializationRequest,
) -> Result<SourceScan, NativeError> {
    request.validate_execution_options()?;
    validate_profile_grammar_versions(&request.profiles)?;
    let profiles = ProfileSet::new(&request.profiles);
    let full_rebuild = requires_full_source_rebuild(request);
    let discovery::Files {
        mut snapshots,
        mut supported,
        diagnostics,
    } = discovery::collect(request, &profiles, None)?;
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

pub(crate) mod confined;
pub(crate) mod syntax;
#[cfg(test)]
mod tests;
