//! Shared field validation for graph operations in Collections and Form.
use super::response::err;
use serde_json::Value;
pub(super) fn require_str<'a>(op: &str, request: &'a Value, key: &str) -> Result<&'a str, Value> {
    match request.get(key).and_then(|v| v.as_str()).map(str::trim) {
        Some(v) if !v.is_empty() => Ok(v),
        _ => Err(err(
            op,
            "INVALID_REQUEST",
            format!("{key} missing or empty"),
        )),
    }
}

pub(super) fn require_string_vec(
    op: &str,
    request: &Value,
    key: &str,
) -> Result<Vec<String>, Value> {
    match request.get(key).and_then(|v| v.as_array()) {
        Some(arr) => {
            let values = arr
                .iter()
                .filter_map(|x| x.as_str().map(str::trim))
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect::<Vec<_>>();
            if values.is_empty() {
                Err(err(
                    op,
                    "INVALID_REQUEST",
                    format!("{key} must be a non-empty string array"),
                ))
            } else {
                Ok(values)
            }
        }
        None => Err(err(
            op,
            "INVALID_REQUEST",
            format!("{key} missing or not an array"),
        )),
    }
}
