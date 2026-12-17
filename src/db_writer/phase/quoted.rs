use super::*;
pub(super) fn parse(tail: &str, quote: char) -> Option<(String, u64)> {
    let mut value = String::new();
    let mut escaped = false;
    for character in tail.chars() {
        if escaped {
            value.push(escape::unescape(character));
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else if character == quote {
            let bytes = fs::metadata(&value).ok()?.len();
            return Some((value, bytes));
        } else {
            value.push(character);
        }
    }
    None
}
