mod descendant;
mod directory;
mod exclusion;
mod file;
mod generated;
mod pattern;
#[cfg(test)]
mod tests;
mod wildcard;

use std::collections::BTreeSet;

/// Shared source-selection policy for scans and refresh watchers.
///
/// Pattern matching intentionally follows the historical materialization and
/// watcher behavior: `*` and `?` match path separators, patterns without a
/// separator match the final path component, and a trailing slash matches a
/// directory and all of its descendants. Generated output is filtered by
/// default, with an explicit include pattern serving as an opt-in.
pub(crate) struct SourceSelection<'a> {
    excluded_parts: &'a BTreeSet<String>,
    include_patterns: &'a [String],
    exclude_patterns: &'a [String],
    ignore_patterns: &'a [String],
}

impl<'a> SourceSelection<'a> {
    pub(crate) fn new(
        excluded_parts: &'a BTreeSet<String>,
        include_patterns: &'a [String],
        exclude_patterns: &'a [String],
        ignore_patterns: &'a [String],
    ) -> Self {
        Self {
            excluded_parts,
            include_patterns,
            exclude_patterns,
            ignore_patterns,
        }
    }
}
