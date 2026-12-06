use super::{GrantExhausted, MutationGrant};

impl MutationGrant {
    pub(crate) fn take_entry(&mut self) -> Result<(), GrantExhausted> {
        self.take_entries(1)
    }
    pub(crate) fn take_entries(&mut self, count: usize) -> Result<(), GrantExhausted> {
        self.check()?;
        if count > self.remaining {
            #[cfg(test)]
            if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
                eprintln!(
                    "cleanup grant entries exhausted: requested={count}, remaining={}",
                    self.remaining
                );
            }
            return Err(GrantExhausted::Entries);
        }
        self.remaining -= count;
        Ok(())
    }
    pub(crate) fn remaining_entries(&self) -> usize {
        self.remaining
    }
}
