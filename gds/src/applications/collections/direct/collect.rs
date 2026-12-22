//! Shared decoding and response envelope for bounded inline Frame programs.
use crate::applications::response::{err, ok};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::fmt::Display;

pub(super) fn run<P: DeserializeOwned, E: Display>(
    op: &str,
    program: &Value,
    code: &str,
    collect: fn(P) -> Result<Value, E>,
) -> Value {
    let input = match P::deserialize(program) {
        Ok(input) => input,
        Err(error) => return err(op, code, error.to_string()),
    };
    match collect(input) {
        Ok(output) => ok(op, output),
        Err(error) => err(op, code, error.to_string()),
    }
}
