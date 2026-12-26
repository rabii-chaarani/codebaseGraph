use super::{GrantExhausted, MutationGrant};

impl MutationGrant {
    pub(crate) fn check(&self) -> Result<(), GrantExhausted> {
        self.check_time()?;
        if self.remaining == 0 {
            Err(GrantExhausted::Entries)
        } else {
            Ok(())
        }
    }
    /// Check before each effect whose entry charge was already reserved. Unlike
    /// check(), this permits performing the final successfully reserved entry.
    pub(crate) fn check_time(&self) -> Result<(), GrantExhausted> {
        let elapsed = self.started.elapsed();
        if elapsed >= self.duration {
            #[cfg(test)]
            if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
                eprintln!(
                    "cleanup grant expired: elapsed_us={} remaining_entries={}",
                    elapsed.as_micros(),
                    self.remaining
                );
            }
            Err(GrantExhausted::Time)
        } else {
            Ok(())
        }
    }
}
