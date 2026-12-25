//! A positional dictionary over the current Corpus document order.
use super::Corpus;
use crate::collections::dataframe::GDSFrameError;
use crate::collections::dataset::language::{TokenSpan, Tokenizer};
use std::collections::HashMap;

#[derive(Debug)]
pub struct CorpusWordIndex {
    pub terms: Vec<String>,
    /// One row per document. Each position identifies a term and its original UTF-8 span.
    pub positions: Vec<Vec<(usize, TokenSpan)>>,
}

impl Corpus {
    pub fn word_index(&self, tokenizer: &impl Tokenizer) -> Result<CorpusWordIndex, GDSFrameError> {
        let mut vocabulary = HashMap::new();
        let mut terms = Vec::new();
        let mut positions = Vec::with_capacity(self.document_count());
        for text in self.read_text_column()? {
            let mut row = Vec::new();
            for token in tokenizer.tokenize(&text) {
                let term = token.text().to_lowercase();
                let index = *vocabulary.entry(term.clone()).or_insert_with(|| {
                    terms.push(term);
                    terms.len() - 1
                });
                row.push((index, token.span()));
            }
            positions.push(row);
        }
        Ok(CorpusWordIndex { terms, positions })
    }
}
