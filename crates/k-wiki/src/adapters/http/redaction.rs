pub(super) fn redact_absolute_paths(input: &str) -> String {
    let mut output = String::new();
    let chars: Vec<char> = input.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if starts_with_url(&chars, index) {
            let end = token_end(&chars, index);
            output.extend(&chars[index..end]);
            index = end;
        } else if chars[index] == '/' {
            output.push_str("[redacted-path]");
            index = token_end(&chars, index);
        } else {
            output.push(chars[index]);
            index += 1;
        }
    }
    output
}

fn token_end(chars: &[char], mut index: usize) -> usize {
    while index < chars.len()
        && !chars[index].is_whitespace()
        && !matches!(chars[index], '"' | '\'' | ')' | ']' | '}' | ',' | ';')
    {
        index += 1;
    }
    index
}
fn starts_with_url(chars: &[char], index: usize) -> bool {
    ["http://", "https://"]
        .iter()
        .any(|prefix| matches_char_slice(chars, index, prefix))
}

fn matches_char_slice(chars: &[char], index: usize, needle: &str) -> bool {
    let needle_chars: Vec<char> = needle.chars().collect();
    chars.get(index..index + needle_chars.len()) == Some(needle_chars.as_slice())
}
