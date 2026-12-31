use super::*;
pub(super) fn text() -> Value {
    json!({"type":"string","minLength":1})
}
pub(super) fn language() -> Value {
    json!({"type":"string","enum":languages()})
}
pub(super) fn limit() -> Value {
    json!({"type":"integer","minimum":1,"maximum":1000})
}
pub(super) fn target() -> Value {
    let index = json!({"type":"integer","minimum":0});
    json!({"path":text(),"byte":index,"node_id":{"type":"object","required":["path","tree_key","ordinal"],"additionalProperties":false,"properties":{"path":text(),"tree_key":text(),"ordinal":index}}})
}
pub(super) fn context() -> Value {
    let mut fields = target();
    fields["limit"] = limit();
    fields["relation"] =
        json!({"type":"string","enum":["current","parent","ancestors","children","siblings"]});
    fields
}
