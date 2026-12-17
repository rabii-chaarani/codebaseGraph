use super::*;
impl SpillRecord for EdgeIdentity {
    type Key = String;

    fn sort_key(&self) -> Self::Key {
        self.id.clone()
    }

    fn key_bytes(key: &Self::Key) -> usize {
        key.len()
    }
}

impl SpillRecord for ConnectorRecord {
    type Key = (String, EndpointSide, String, String, String, String, String);

    fn sort_key(&self) -> Self::Key {
        (
            self.relation.clone(),
            self.side,
            self.from_type.clone(),
            self.to_type.clone(),
            self.from_id.clone(),
            self.to_id.clone(),
            self.role.clone(),
        )
    }

    fn key_bytes(key: &Self::Key) -> usize {
        key.0
            .len()
            .saturating_add(key.2.len())
            .saturating_add(key.3.len())
            .saturating_add(key.4.len())
            .saturating_add(key.5.len())
            .saturating_add(key.6.len())
    }
}
