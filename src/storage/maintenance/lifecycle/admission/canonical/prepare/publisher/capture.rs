use super::super::resources::Resources;
use super::scope::RootFacts;
use super::{binding, scope, selector, state::Publisher};
use crate::storage::maintenance::lifecycle::admission::{AdmissionError, Path, RootOriginBinding};

pub(in super::super) fn capture(
    root: &Path,
    facts: RootFacts,
    resources: &mut Resources,
) -> Result<Publisher, AdmissionError> {
    let (entry, file, observed) = binding::read(root, resources)?;
    scope::require_scope(&observed, facts)?;
    let selector = selector::capture(root, observed.selector, &mut resources.scratch)?;
    let (root, coordination, incarnation, cohort) = facts;
    let scope = RootOriginBinding {
        root,
        coordination,
        incarnation,
        cohort,
        publication_binding: entry.stamp.unwrap().identity(),
    };
    Ok(Publisher {
        entry,
        selector,
        scope,
        file,
    })
}
