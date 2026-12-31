use super::*;
use std::{collections::BTreeMap, path::PathBuf, time::Instant};

fn inventory(dir: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut entries = BTreeMap::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            entries.extend(inventory(&path));
            entries.insert(path, None);
        } else {
            let bytes = fs::read(&path).unwrap();
            entries.insert(path, Some(bytes));
        }
    }
    entries
}

#[test]
fn transient_operations() {
    let app = "from lib import validate as check\ndef run(x):\n    return check(x)\n";
    let lib = "def validate(y):\n    return y\n";
    let files = vec![
        python_input("app.py", app),
        python_input("lib.py", lib),
        python_input("unused.py", "def untouched(): pass"),
    ];
    with_files("qualify", files, |root| {
        let before = inventory(root);
        let mut generation = None;
        let reverse = json!({"path":"lib.py","byte":4,"scope":"app.py"});
        let cases = [
            (
                "local",
                "resolve",
                json!({"path":"app.py","byte":app.rfind('x').unwrap()}),
                1,
                10,
            ),
            (
                "import",
                "resolve",
                json!({"path":"app.py","byte":app.rfind("check").unwrap()}),
                2,
                30,
            ),
            (
                "outgoing",
                "calls",
                json!({"path":"app.py","byte":app.find("run").unwrap()}),
                2,
                50,
            ),
            ("references", "references", reverse.clone(), 2, 150),
            ("impact", "impact", reverse, 2, 500),
        ];
        for (label, op, args, files, goal) in cases {
            let mut times = Vec::new();
            for _ in 0..21 {
                let input = args.clone();
                let start = Instant::now();
                let result = call(root, op, input).unwrap();
                times.push(start.elapsed().as_micros());
                assert_eq!(result["complete"], true, "{result}");
                assert_eq!(result["files_examined"], files);
                assert!(result["generation"].is_string());
                assert_eq!(
                    &result["generation"],
                    generation.get_or_insert_with(|| result["generation"].clone())
                );
                verify(label, &result);
            }
            report(label, times, goal);
            assert_eq!(inventory(root), before);
        }
    });
}
fn verify(label: &str, r: &Value) {
    match label {
        "local" => assert_eq!(r["definition"]["preview"], "x"),
        "import" => assert_eq!(r["definition"]["id"]["path"], "lib.py"),
        "outgoing" => assert_eq!(r["edges"][0]["callee"]["preview"], "validate"),
        "references" => assert_eq!(r["references"][0]["site"]["path"], "app.py"),
        "impact" => assert_eq!(r["affected"][0]["definition"]["preview"], "run"),
        _ => unreachable!(),
    }
}
fn report(label: &str, mut times: Vec<u128>, goal: u128) {
    let first = times.remove(0);
    times.sort_unstable();
    let misses = times.iter().filter(|&&v| v >= goal * 1000).count();
    eprintln!(
        "{label} us first={first} median={} p95={} max={} misses={misses}/20",
        (times[9] + times[10]) / 2,
        times[18],
        times[19]
    );
}
