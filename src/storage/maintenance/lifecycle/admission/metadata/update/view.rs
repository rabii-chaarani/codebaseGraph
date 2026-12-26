#[cfg(test)]
use super::CommitFact;
use super::PreparedControlUpdate;

impl PreparedControlUpdate {
    pub(crate) fn effects(&self) -> usize {
        self.effects
    }
    #[cfg(test)]
    pub(crate) fn next(&self) -> CommitFact {
        self.next
    }
}
