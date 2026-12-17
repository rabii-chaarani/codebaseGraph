use super::{parse::parsed, tokens::check_tokens};
pub fn count() -> usize {
    let mut boundaries = 0;
    for prefix in [4092, 4093, 4094, 4095, 4096, 4097] {
        for value in ["é", "😀", "\u{10ffff}", "\0\u{1f}\n"] {
            let mut input = vec![b' '; prefix];
            input.extend(serde_json::to_vec(value).unwrap());
            for chunk in [1, 2, 3, 7, 4095, 4096, 4097] {
                check_tokens(&input, chunk);
                boundaries += 1;
            }
        }
    }
    for depth in 1..=130 {
        for kind in [0, 1] {
            let input = if kind == 0 {
                format!("{}0{}", "[".repeat(depth), "]".repeat(depth))
            } else {
                format!("{}0{}", "{\"x\":".repeat(depth), "}".repeat(depth))
            };
            assert_eq!(
                parsed(input.as_bytes(), 1).is_ok(),
                serde_json::from_str::<serde_json::Value>(&input).is_ok(),
                "depth={depth},kind={kind}"
            );
            boundaries += 1;
        }
    }
    boundaries
}
