//! Application response envelope shared by TSJSON and REST.
use serde_json::Value;

pub(crate) fn ok(op: &str, data: Value) -> Value {
    serde_json::json!({
        "ok": true,
        "op": op,
        "data": data,
    })
}

pub(crate) fn err(op: &str, code: &str, message: impl Into<String>) -> Value {
    serde_json::json!({
        "ok": false,
        "op": op,
        "error": {
            "code": code,
            "message": message.into(),
        }
    })
}
