use super::super::super::super::super::super::super::address::terminal_name_address;
use super::Applies;

impl Applies<'_> {
    pub(super) fn in_pass(&self, name: &[u8]) -> bool {
        terminal_name_address(self.kind, name).is_some_and(|address| {
            self.after
                .is_none_or(|after| (address > after) == (self.pass == 0))
        })
    }
}
