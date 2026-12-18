//! LogicFrame study of conceptual validity. Every decision must have a
//! Corpus witness and agree with the matching token spans in that document.
use super::*;
use gds::collections::dataframe::{
    col, lit,
    pl::{NamedFrom, Series},
    GDSDataFrame,
};
use gds::collections::dataset::{
    corpus::Corpus,
    language::{WhitespaceTokenizer, WordPunctTokenizer},
    logic::Logic,
    prelude::*,
};
use gds::meta_frame;

const SOME: &str = "exists x.Contains(x)";
const ALL: &str = "all x.Contains(x)";
const MODULE: &str = "token-membership";

pub fn specification(tokenizers: &[&str]) -> Value {
    json!({
        "tokenizers": tokenizers, "module": MODULE, "feature": "has_token",
        "rule": "Count exact, case-sensitive token matches in each document. The Feature is true when the count exceeds zero.",
        "predicate": "Contains", "sentences": [SOME, ALL],
    })
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub tokenizer: String,
    corpus: String,
    token: String,
}

pub fn run(input: Input) -> Result<Value> {
    let texts: Vec<_> = input
        .corpus
        .lines()
        .filter(|s| !s.trim().is_empty())
        .collect();
    if !(1..=24).contains(&texts.len())
        || input.corpus.encode_utf16().count() > 4096
        || !(1..=80).contains(&input.token.encode_utf16().count())
        || input.token.contains(char::is_whitespace)
    {
        return Err("Expected 1–24 short documents and one token without whitespace".into());
    }
    let corpus = Corpus::from_texts(&texts)?;
    let tokens = match input.tokenizer.as_str() {
        "WordPunct" => corpus.tokenize(&WordPunctTokenizer::new())?,
        "Whitespace" => corpus.tokenize(&WhitespaceTokenizer)?,
        _ => return Err("Unknown tokenizer".into()),
    };
    let counts: Vec<u32> = tokens
        .iter()
        .map(|doc| doc.iter().filter(|t| t.text() == input.token).count() as u32)
        .collect();
    // The observation and text share Corpus row order. revise checks the
    // identities and text against the immutable document witnesses.
    let mut table = corpus.dataset().table().dataframe().clone();
    table.with_column(Series::new("matches".into(), counts.clone()).into())?;
    let corpus = corpus.revise(&Dataset::new(GDSDataFrame::new(table)))?;
    let meta = meta_frame! {
        model: ModelSpec {
            id: ModelId("doctrine.token-membership".into()), kind: ModelKind::FeatureModel,
            input: ModelView::Tokens, output: ModelView::Features, description: None
        },
        features: { "has_token" => col("matches").gt(lit(0_u32)) },
        plan: Plan::from_dataset(corpus.dataset().clone()).named("measure-token-membership"),
    }?;
    let mut frame = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?;
    let structure = frame.structure_from_feature("has_token")?;
    let module = structure.module(MODULE).ok_or("Missing realized module")?;
    if let Some(refusal) = frame.admit_modules(vec![module])?.first() {
        return Err(format!("Language module refused: {refusal:?}").into());
    }
    let interpretation = structure.interpret_unary("Contains")?;
    let judgment = interpretation.judgment();
    let mut rows = Vec::new();
    for (index, (id, text)) in frame.corpus().document_texts()?.into_iter().enumerate() {
        let value = judgment.values[&id]
            .as_deref()
            .ok_or("Missing judgment")?
            .parse::<bool>()?;
        if value != (counts[index] > 0) {
            return Err("Judgment differs from the token evidence".into());
        }
        let spans: Vec<_> = tokens[index]
            .iter()
            .map(|t| {
                json!({
                    "text": t.text(), "start": t.span().start(), "end": t.span().end(),
                    "matched": t.text() == input.token
                })
            })
            .collect();
        rows.push(
            json!({"id":id, "text":text, "source":interpretation.selection().documents()[&id],
            "tokens":spans, "matches":counts[index], "value":value}),
        );
    }
    Ok(json!({
        "tokenizer":input.tokenizer, "token":input.token, "documents":rows,
        "model":judgment.model, "stage":judgment.stage_end, "lfEnd":frame.lf_end()?,
        "some": Logic::satisfies_unary(&interpretation, SOME)?,
        "all": Logic::satisfies_unary(&interpretation, ALL)?,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn study(tokenizer: &str, corpus: &str, token: &str) -> Result<Value> {
        run(Input {
            tokenizer: tokenizer.into(),
            corpus: corpus.into(),
            token: token.into(),
        })
    }
    #[test]
    fn boundaries_change_the_universal_claim_over_the_same_sources() -> Result<()> {
        let text = "logic.\n\nlogic and logic";
        let split = study("WordPunct", text, "logic")?;
        let whole = study("Whitespace", text, "logic")?;
        assert_eq!(split["all"], true);
        assert_eq!(whole["all"], false);
        assert_eq!(whole["some"], true);
        assert_eq!(
            whole["documents"][0]["source"],
            split["documents"][0]["source"]
        );
        assert_eq!(split["documents"][1]["matches"], 2);
        assert_eq!(whole["documents"][0]["value"], false);
        Ok(())
    }
    #[test]
    fn token_evidence_uses_utf8_byte_offsets_and_document_identity() -> Result<()> {
        let result = study("WordPunct", "café Śiva!\ncafé Śiva!", "Śiva")?;
        let rows = &result["documents"];
        assert_ne!(rows[0]["id"], rows[1]["id"]);
        assert_eq!(
            rows[0]["tokens"][1],
            json!({"text":"Śiva","start":6,"end":11,"matched":true})
        );
        assert_eq!(
            study("Whitespace", "logical Logic", "logic")?["some"],
            false
        );
        assert!(study("WordPunct", " \n", "logic").is_err());
        assert!(study("Unknown", "one", "one").is_err());
        Ok(())
    }
}
