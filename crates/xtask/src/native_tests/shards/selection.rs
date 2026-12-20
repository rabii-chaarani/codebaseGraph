use super::*;
impl Shard {
    pub(in crate::native_tests) fn parse(value: &str) -> Result<Self, String> {
        let invalid = || format!("invalid test shard {value}; expected I/N with 1 <= I <= N <= 16");
        let (part, total) = value.split_once('/').ok_or_else(invalid)?;
        let part: usize = part.parse().map_err(|_| invalid())?;
        let total: usize = total.parse().map_err(|_| invalid())?;
        if part == 0 || part > total || total > 16 {
            return Err(invalid());
        }
        Ok(Self { part, total })
    }
    pub(in crate::native_tests) fn commands(
        self,
        base: &[String],
        listing: &str,
    ) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
        let names = self.select(listing, base.iter().any(|arg| arg == "--lib"));
        let commands = chunks(base, &names)?;
        Ok((names, commands))
    }
}
