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
        let names = self.select(listing);
        let commands = chunks(base, &names)?;
        Ok((names, commands))
    }
    fn select(self, listing: &str) -> Vec<String> {
        let all: BTreeSet<_> = listing
            .lines()
            .filter_map(|l| l.strip_suffix(": test"))
            .map(str::to_owned)
            .collect();
        // Spread contiguous module families, including the expensive collector
        // and lifecycle fixtures, evenly across the required serial runners.
        all.into_iter()
            .enumerate()
            .filter_map(|(index, name)| (index % self.total + 1 == self.part).then_some(name))
            .collect()
    }
}
