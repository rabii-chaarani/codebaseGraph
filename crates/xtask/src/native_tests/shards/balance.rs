use super::*;
impl Shard {
    pub(super) fn select(self, listing: &str, unit: bool) -> Vec<String> {
        let ranked = rank(listing);
        let mut loads = vec![0; self.total];
        // The fixed Windows unit preflight runs once on part one (842 s).
        if unit && ranked.first().is_some_and(|(weight, _)| weight.0 > 1) {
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
                selected.push(name.to_owned());
            }
        }
        selected.sort_unstable();
        selected
    }
}

// Seconds, former shard, exact libtest name, cohort. Use deciseconds for small unseen cases.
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

fn rank(listing: &str) -> Vec<(std::cmp::Reverse<u64>, &str)> {
    let weights = durations();
    let mut ranked: Vec<_> = listing
        .lines()
        .filter_map(|line| line.strip_suffix(": test"))
        .map(|name| {
            (
                std::cmp::Reverse(weights.get(name).copied().unwrap_or(1)),
                name,
            )
        })
        .collect();
    ranked.sort_unstable();
    ranked.dedup();
    ranked
}
