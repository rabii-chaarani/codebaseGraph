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
    fn select(self, listing: &str, unit: bool) -> Vec<String> {
        let all: BTreeSet<_> = listing
            .lines()
            .filter_map(|l| l.strip_suffix(": test"))
            .map(str::to_owned)
            .collect();
        let weights = durations();
        let mut ranked: Vec<_> = all
            .into_iter()
            .map(|name| {
                let weight = weights.get(name.as_str()).copied().unwrap_or(1);
                (std::cmp::Reverse(weight), name)
            })
            .collect();
        ranked.sort_unstable();
        let mut loads = vec![0; self.total];
        // The fixed Windows unit preflight runs once on part one (842 s).
        if unit {
            loads[0] = 8420;
        }
        let mut selected = Vec::new();
        for (std::cmp::Reverse(weight), name) in ranked {
            let (index, load) = loads
                .iter_mut()
                .enumerate()
                .min_by_key(|(_, v)| **v)
                .unwrap();
            *load += weight;
            if index + 1 == self.part {
                selected.push(name);
            }
        }
        selected.sort_unstable();
        selected
    }
}

// Seconds, former shard, exact libtest name. Use deciseconds for small unseen cases.
fn durations() -> std::collections::BTreeMap<&'static str, u64> {
    include_str!("windows.txt")
        .lines()
        .map(|line| {
            let mut fields = line.split_whitespace();
            let seconds = fields.next().unwrap().parse::<u64>().unwrap();
            (fields.nth(1).unwrap(), seconds * 10)
        })
        .collect()
}
