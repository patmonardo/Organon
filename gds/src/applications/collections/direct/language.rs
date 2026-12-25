//! Stateless LogicFrame:Language calls. The caller supplies the vocabulary.
use crate::collections::dataset::{feature::FeatValue, language::Language};
use serde::Deserialize;
use serde_json::{json, Value};
use std::error::Error;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Tokenize {
    text: String,
}

pub(super) fn tokenize(input: Tokenize) -> Result<Value, Box<dyn Error>> {
    if input.text.encode_utf16().count() > 4096 {
        return Err("Use at most 4096 UTF-16 code units".into());
    }
    let tokens = Language::tokenize(&input.text);
    Ok(json!({ "tokens": tokens.iter().map(|token| json!({
        "text": token.text(), "start": token.span().start(), "end": token.span().end(),
    })).collect::<Vec<_>>() }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Parse {
    grammar: String,
    tokens: Vec<String>,
}

pub(super) fn parse(input: Parse) -> Result<Value, Box<dyn Error>> {
    if input
        .tokens
        .iter()
        .any(|word| word.is_empty() || word.encode_utf16().count() > 128)
    {
        return Err("Expected nonempty tokens up to 128 UTF-16 code units".into());
    }
    let grammar = Language::grammar(&input.grammar)?;
    let mut readings = Vec::new();
    for parsed in Language::parse(&grammar, &input.tokens)? {
        let mut features = serde_json::Map::new();
        for (key, value) in parsed.features {
            features.insert(
                key,
                match value {
                    FeatValue::Number(n) => json!(n),
                    FeatValue::Text(s) => json!(s),
                    FeatValue::Bool(b) => json!(b),
                    _ => return Err("Expected ground feature values".into()),
                },
            );
        }
        readings.push(json!({ "features": features, "tree": parsed.tree.format_pretty(2) }));
    }
    Ok(json!({ "readings": readings }))
}
