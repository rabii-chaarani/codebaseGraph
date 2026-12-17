use super::*;
impl LocalWikiService {
    pub(super) fn get_recent_changes(&self, request: &GetRecentChangesRequest) -> OperationResult {
        let projection = self.projection()?;
        let mut changes = find_bundle(&projection, &request.bundle_id)?
            .directories
            .iter()
            .filter(|directory| {
                request
                    .path
                    .as_ref()
                    .map(|path| directory.path == *path)
                    .unwrap_or(directory.path.is_empty())
            })
            .flat_map(|directory| directory.log_entries.clone())
            .collect::<Vec<_>>();
        changes.sort_by(|left, right| right.date.cmp(&left.date));
        changes.truncate(limit(request.limit));
        Ok(WikiOperationResponse::RecentChanges(changes))
    }
}
pub(super) fn limit(value: usize) -> usize {
    value.clamp(1, 500)
}
