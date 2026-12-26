mod boundaries;
mod chunks;
mod mutations;
mod parse;
mod span;
mod tokens;
use self::{mutations::candidates, parse::parsed, tokens::check_tokens};

const SEEDS: &[&[u8]] = &[
    b"0",
    b"-0",
    b"1.25e-3",
    b"true",
    b"false",
    b"null",
    b"[]",
    b"{}",
    br#"{"z":[0,true,null,"space \n\t\u0000\u001f\uD83D\uDE00"],"a":{"x":3}}"#,
    br#"["\"\\\/\b\f\n\r\t","\u007f\u0080\u07ff\u0800\ud7ff\ue000\udbff\udfff"]"#,
    br#"{"x":1,"x":2}"#,
];
pub fn json_checks() -> (usize, usize) {
    let mut changed = 0;
    for seed in SEEDS {
        assert!(serde_json::from_slice::<serde_json::Value>(seed).is_ok());
        for chunk in [1, 2, 3, 7, 4095, 4096, 4097] {
            check_tokens(seed, chunk);
        }
        for index in 0..=seed.len() {
            for candidate in candidates(seed, index) {
                let expected = serde_json::from_slice::<serde_json::Value>(&candidate).is_ok();
                assert_eq!(
                    parsed(&candidate, 3).is_ok(),
                    expected,
                    "candidate={candidate:?}"
                );
                changed += 1;
            }
        }
    }
    (changed, boundaries::count())
}
