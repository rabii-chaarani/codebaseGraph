use super::*;
impl McpHttpState {
    pub(in crate::adapters) fn next_session_id_with<F, E>(
        &self,
        fill_random: F,
    ) -> Result<String, SessionIdGenerationError>
    where
        F: FnOnce(&mut [u8]) -> Result<(), E>,
    {
        let mut random = [0u8; 32];
        fill_random(&mut random).map_err(|_| SessionIdGenerationError::Entropy)?;

        let suffix = session_suffix(&random);
        let session_id = format!("native-http-session-{suffix}");
        if self.sessions.contains_key(&session_id) {
            return Err(SessionIdGenerationError::Collision);
        }
        Ok(session_id)
    }

    pub(in crate::adapters) fn snapshot_session(&self, session_id: &str) -> Option<Self> {
        self.sessions.get(session_id).cloned().map(|session| Self {
            sessions: BTreeMap::from([(session_id.to_string(), session)]),
        })
    }
}
