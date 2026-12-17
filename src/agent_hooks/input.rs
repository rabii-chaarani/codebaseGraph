use super::*;
pub(super) fn get_string<'a>(input: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|key| input.get(*key).and_then(Value::as_str))
}

pub(super) fn truncate_chars(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

pub(super) fn truncate_utf8_bytes(value: &str, max: usize) -> String {
    if value.len() <= max {
        return value.to_string();
    }
    let mut boundary = max;
    while boundary > 0 && !value.is_char_boundary(boundary) {
        boundary -= 1;
    }
    value[..boundary].to_string()
}

pub(super) fn prompt_from_input(input: &Value) -> String {
    truncate_utf8_bytes(
        get_string(input, &["prompt", "user_prompt", "userPrompt", "message"]).unwrap_or(""),
        MAX_PROMPT_BYTES,
    )
}

pub(super) fn input_session_id(input: &Value, prompt: &str) -> String {
    get_string(
        input,
        &[
            "session_id",
            "sessionId",
            "conversation_id",
            "conversationId",
        ],
    )
    .unwrap_or(prompt)
    .to_string()
}
