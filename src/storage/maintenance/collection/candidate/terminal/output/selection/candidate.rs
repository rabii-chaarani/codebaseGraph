mod origin;

use super::super::receipt::nonce;
use crate::storage::locks::created_file_nonce;
use crate::storage::maintenance::collection::candidate::terminal::output::selection::Search;
use crate::storage::maintenance::collection::candidate::terminal::scope::workspace_scope_matches;
use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::lifecycle::controls::workspace_origin_name;
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;

impl Search<'_, '_> {
    pub(super) fn compatible_receipt(
        &self,
        entry: &[u8],
        directories: bool,
        report: &mut CandidateReport,
    ) -> std::io::Result<bool> {
        let Some((file, fact)) = self.read_origin(entry) else {
            return Ok(false);
        };
        if created_file_nonce(&file)? != Some(nonce(&fact)) {
            report.unknown = true;
            return Ok(false);
        }
        if fact.directory != directories || !matches_scope_and_name(self, &fact, entry) {
            return Ok(false);
        }
        if fact.directory {
            return self.directory_is_eligible(&file, &fact);
        }
        Ok(true)
    }
}

fn matches_scope_and_name(
    context: &Search<'_, '_>,
    fact: &WorkspaceOriginFacts,
    name: &[u8],
) -> bool {
    let binding = fact.binding;
    workspace_scope_matches(fact, context.context.scope)
        && workspace_origin_name(
            &binding.scope.incarnation,
            binding.parent,
            binding.output,
            &binding.operation,
        ) == name
}
