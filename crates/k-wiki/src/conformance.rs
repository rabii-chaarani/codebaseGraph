//! OKF conformance profiles and validation.

use crate::{
    bundle::{BundleEntryKind, FrontmatterState, LoadedBundle},
    diagnostic::{Diagnostic, DiagnosticSeverity},
    memory::{metadata_from_value, validate_memory_id, AGENT_MEMORY_EXTENSION, AGENT_MEMORY_TYPE},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConformanceProfile {
    Consume,
    Conformant,
    Recommended,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConformanceReport {
    pub profile: ConformanceProfile,
    pub accepted: bool,
    pub diagnostics: Vec<Diagnostic>,
}

mod guidance;
mod recommended;
mod report;
mod required;
#[cfg(test)]
mod tests;
use recommended::apply_recommended_guidance;
use report::diagnostic_order;
use required::{validate_concept, validate_index, validate_log};
pub fn validate_bundle(bundle: &LoadedBundle, profile: ConformanceProfile) -> ConformanceReport {
    let mut diagnostics = bundle.diagnostics.clone();

    for entry in &bundle.entries {
        match entry.kind {
            BundleEntryKind::Concept => validate_concept(entry, &mut diagnostics),
            BundleEntryKind::Index => validate_index(entry, &mut diagnostics),
            BundleEntryKind::Log => validate_log(entry, &mut diagnostics),
        }
    }

    apply_recommended_guidance(bundle, &mut diagnostics);
    diagnostics.sort_by(diagnostic_order);

    let accepted = accepts_diagnostics(profile, &diagnostics);

    ConformanceReport {
        profile,
        accepted,
        diagnostics,
    }
}

pub(crate) fn accepts_diagnostics(profile: ConformanceProfile, diagnostics: &[Diagnostic]) -> bool {
    match profile {
        ConformanceProfile::Consume => true,
        ConformanceProfile::Conformant => diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != DiagnosticSeverity::Error),
        ConformanceProfile::Recommended => diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity == DiagnosticSeverity::Info),
    }
}
