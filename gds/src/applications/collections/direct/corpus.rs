//! Build a portable word index without accepting file paths or returning raw frames.
use crate::collections::dataset::{corpus::Corpus, language::RegexpTokenizer};
use serde::Deserialize;
use serde_json::{json, Value};
use std::error::Error;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Documents {
    documents: Vec<String>,
}

pub(super) fn word_index(input: Documents) -> Result<Value, Box<dyn Error>> {
    let texts = &input.documents;
    if !(1..=25000).contains(&texts.len())
        || texts.iter().any(|s| s.encode_utf16().count() > 4096)
        || texts
            .iter()
            .map(|s| s.encode_utf16().count())
            .sum::<usize>()
            > 1_500_000
    {
        return Err(
            "Use 1–25000 documents, at most 4096 UTF-16 units each and 1500000 total".into(),
        );
    }
    let tokenizer = RegexpTokenizer::new(r"[\p{L}\p{N}][\p{L}\p{M}\p{N}]*")?;
    let index = Corpus::from_texts(texts)?.word_index(&tokenizer)?;
    if index.positions.iter().map(Vec::len).sum::<usize>() > 250000 {
        return Err("Split this corpus into batches of at most 250000 words".into());
    }
    // Compact triples avoid repeating object keys for every word in a large collection.
    let positions: Vec<Vec<usize>> = index
        .positions
        .into_iter()
        .map(|row| {
            row.into_iter()
                .flat_map(|(id, span)| [id, span.start(), span.end()])
                .collect()
        })
        .collect();
    Ok(json!({ "terms": index.terms, "positions": positions }))
}
