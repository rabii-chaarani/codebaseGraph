use super::*;

#[test]
fn replay_windows_serial_timings() {
    for cohort in ["unit", "generation", "integration"] {
        let mut old = [0; 4];
        if cohort == "unit" {
            old[0] = 842;
        }
        let mut new = old;
        let mut times = std::collections::BTreeMap::new();
        for line in include_str!("../windows.txt").lines() {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields[3] != cohort {
                continue;
            }
            let seconds = fields[0].parse::<u32>().unwrap();
            old[fields[1].parse::<usize>().unwrap() - 1] += seconds;
            assert!(times.insert(fields[2], seconds).is_none());
        }
        replay(&mut new, times, cohort);
        eprintln!("{cohort} seconds {old:?} -> {new:?}");
        assert!(new.iter().max() <= old.iter().max());
        if cohort != "generation" {
            assert!(new.iter().max() < old.iter().max());
        }
    }
}

fn replay(loads: &mut [u32; 4], mut times: std::collections::BTreeMap<&str, u32>, cohort: &str) {
    let listing = times
        .keys()
        .map(|s| format!("{s}: test\n"))
        .collect::<String>();
    let base = if cohort == "unit" { "--lib" } else { "--test" };
    for (i, load) in loads.iter_mut().enumerate() {
        let shard = Shard {
            part: i + 1,
            total: 4,
        };
        for name in shard.commands(&[base.into()], &listing).unwrap().0 {
            *load += times.remove(name.as_str()).unwrap();
        }
    }
    assert!(times.is_empty());
}
