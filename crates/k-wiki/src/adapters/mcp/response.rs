use super::*;
pub fn rpc_error(request_id: Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": request_id,
        "error": {
            "code": code,
            "message": message,
        }
    })
}

fn rpc_transport_error(request_id: Value, code: i64, error: TransportError) -> Value {
    let mut response = rpc_error(request_id, code, &error.message);
    response["error"]["data"] = json!({
        "code": error.code,
        "details": error.details,
        "retryable": error.retryable,
    });
    response
}

pub(super) fn encode(request_id: Value, result: Result<Value, TransportError>) -> Option<Value> {
    match result {
        Ok(payload) => Some(json!({
            "jsonrpc": "2.0",
            "id": request_id,
            "result": payload
        })),
        Err(error) if error.code == "unsupported_method" => {
            Some(rpc_transport_error(request_id, -32601, error))
        }
        Err(error) => Some(rpc_transport_error(request_id, -32602, error)),
    }
}
