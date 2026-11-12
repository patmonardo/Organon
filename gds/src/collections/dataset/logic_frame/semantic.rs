//! `SemanticFrame`: the earlier Corpus + fitted language model + formulas pairing.
//!
//! This is what `LogicFrame` was before the Dyad (`DataFrame`, `MetaFrame`) became its root: a Corpus, a
//! fitted `LanguageModel`, and parsed first-order formulas. It is kept only for the Shell's semantic
//! readiness account (`shell/core.rs`) until the Shell is rewired onto the LogicFrame; it is superseded
//! by [`LogicFrame`](super::LogicFrame) and by Language modules, and is to be deleted.

use std::fmt;

use crate::collections::dataframe::GDSFrameError;
use crate::collections::dataset::corpus::Corpus;
use crate::collections::dataset::dsl::functions::model::preprocessing::padded_everygram_pipeline;
use crate::collections::dataset::language::tokenizer::Tokenizer;
use crate::collections::dataset::language::{LanguageModel, LmError};
use crate::collections::dataset::logic::Formula;
use crate::collections::dataset::meta_frame::MetaFrameMaterialization;
use crate::form::program::ProgramFeature;
use crate::ml::nlp::sem::logic::{LogicParseError, LogicParser};

#[derive(Debug)]
pub enum LogicError {
    Frame(GDSFrameError),
    Lm(LmError),
    Logic(LogicParseError),
}

impl From<GDSFrameError> for LogicError {
    fn from(e: GDSFrameError) -> Self {
        Self::Frame(e)
    }
}

impl From<LmError> for LogicError {
    fn from(e: LmError) -> Self {
        Self::Lm(e)
    }
}

impl From<LogicParseError> for LogicError {
    fn from(e: LogicParseError) -> Self {
        Self::Logic(e)
    }
}

impl fmt::Display for LogicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frame(e) => write!(f, "frame error: {e}"),
            Self::Lm(e) => write!(f, "lm error: {e}"),
            Self::Logic(e) => write!(f, "logic error: {e}"),
        }
    }
}

impl std::error::Error for LogicError {}

#[derive(Debug, Clone)]
pub struct SemanticFrame<L> {
    corpus: Corpus,
    lm: L,
    formulas: Vec<Formula>,
    materialization: Option<MetaFrameMaterialization>,
}

impl<L> SemanticFrame<L> {
    pub fn new(corpus: Corpus, lm: L) -> Self {
        Self::with_formulas(corpus, lm, Vec::new())
    }

    pub fn with_formulas(corpus: Corpus, lm: L, formulas: Vec<Formula>) -> Self {
        Self {
            corpus,
            lm,
            formulas,
            materialization: None,
        }
    }

    pub fn corpus(&self) -> &Corpus {
        &self.corpus
    }

    pub fn corpus_mut(&mut self) -> &mut Corpus {
        &mut self.corpus
    }

    pub fn lm(&self) -> &L {
        &self.lm
    }

    pub fn lm_mut(&mut self) -> &mut L {
        &mut self.lm
    }

    pub fn formulas(&self) -> &[Formula] {
        &self.formulas
    }

    pub fn formulas_mut(&mut self) -> &mut Vec<Formula> {
        &mut self.formulas
    }

    /// Bind the returned SemanticFrame to the DataFrame appearance and MetaFrame
    /// mediation that produced it. This is the executable form of
    /// `SemanticFrame = DataFrame | MetaFrame`; neither side is discarded.
    pub fn with_materialization(mut self, materialization: MetaFrameMaterialization) -> Self {
        self.materialization = Some(materialization);
        self
    }

    pub fn materialization(&self) -> Option<&MetaFrameMaterialization> {
        self.materialization.as_ref()
    }

    pub fn ingest_formulas<I>(&mut self, formulas: I)
    where
        I: IntoIterator<Item = ProgramFeature>,
    {
        self.formulas
            .extend(formulas.into_iter().map(Formula::from));
    }

    pub fn parse_formulas(&mut self) -> usize {
        let parser = LogicParser::new();
        let mut parsed = 0usize;

        for form in &mut self.formulas {
            match parser.parse(&form.text) {
                Ok(expr) => {
                    form.expr = Some(expr);
                    form.error = None;
                    parsed += 1;
                }
                Err(e) => {
                    form.expr = None;
                    form.error = Some(e.to_string());
                }
            }
        }

        parsed
    }

    pub fn into_parts(self) -> (Corpus, L) {
        (self.corpus, self.lm)
    }
}

impl<L: LanguageModel> SemanticFrame<L> {
    pub fn fit<T: Tokenizer>(corpus: Corpus, mut lm: L, tokenizer: &T) -> Result<Self, LogicError> {
        fit_lm(&corpus, &mut lm, tokenizer)?;
        Ok(Self::new(corpus, lm))
    }

    pub fn refit<T: Tokenizer>(&mut self, tokenizer: &T) -> Result<(), LogicError> {
        fit_lm(&self.corpus, &mut self.lm, tokenizer)
    }
}

fn fit_lm<L: LanguageModel, T: Tokenizer>(
    corpus: &Corpus,
    lm: &mut L,
    tokenizer: &T,
) -> Result<(), LogicError> {
    let tokenized = corpus.tokenize(tokenizer)?;
    let text = tokenized
        .into_iter()
        .map(|doc| {
            doc.into_iter()
                .map(|token| token.text().to_string())
                .collect::<Vec<String>>()
        })
        .collect::<Vec<Vec<String>>>();
    let (train, vocab) = padded_everygram_pipeline(lm.order(), &text);
    lm.fit(train, Some(vocab))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::language::tokenizer::WhitespaceTokenizer;
    use crate::collections::dataset::language::MLE;
    use crate::form::program::ProgramFeatureKind;

    #[test]
    fn logic_frame_pairs_corpus_with_fitted_lm() {
        let corpus = Corpus::from_texts(&["alpha beta alpha"]).expect("corpus");
        let semantic = SemanticFrame::fit(corpus, MLE::new(2), &WhitespaceTokenizer).expect("sem");

        assert_eq!(semantic.corpus().document_count(), 1);
        assert_eq!(semantic.lm().order(), 2);
        assert!(semantic.lm().vocab().len() > 0);
    }

    #[test]
    fn formulas_parse_logic_expressions() {
        let corpus = Corpus::from_texts(&["alpha beta"]).expect("corpus");
        let mut semantic = SemanticFrame::new(corpus, MLE::new(1));

        semantic.ingest_formulas(vec![
            ProgramFeature::new(
                ProgramFeatureKind::Judgment,
                "all x. (human(x) -> mortal(x))".to_string(),
                "test".to_string(),
            ),
            ProgramFeature::new(
                ProgramFeatureKind::Inference,
                "all x.".to_string(),
                "test".to_string(),
            ),
        ]);

        assert_eq!(semantic.parse_formulas(), 1);
        assert!(semantic.formulas()[0].parsed());
        assert!(semantic.formulas()[1].error.is_some());
    }

    #[test]
    fn logic_frame_preserves_dataframe_and_metaframe_return() {
        use crate::collections::dataframe::{col, lit};
        use crate::collections::dataset::feature::Feature;
        use crate::collections::dataset::meta_frame::MetaFrame;
        use crate::collections::dataset::model::prep::FeatureMark;
        use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};
        use crate::collections::dataset::plan::{EvalMode, Plan, PlanEnv, PlanSource};
        use crate::collections::dataset::Dataset;
        use crate::tbl_def;

        let dataset = Dataset::new(tbl_def!((value: i64 => [1, 2, 3])).expect("table"));
        let spec = ModelSpec {
            id: ModelId("model:numeric".to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        };
        let positive = Feature::additive(
            PlanSource::Var("ds".to_string()),
            "positive",
            col("value").gt(lit(0_i64)),
        );
        let meta_frame = MetaFrame::build(
            spec,
            None,
            vec![FeatureMark::contingent(positive)],
            Plan::from_dataset(dataset).filter(col("value").gt(lit(1_i64))),
        )
        .expect("MetaFrame");
        let materialization = meta_frame
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("materialization");

        let logic_frame = SemanticFrame::new(
            Corpus::from_texts(&["one two"]).expect("corpus"),
            MLE::new(1),
        )
        .with_materialization(materialization);
        let returned = logic_frame.materialization().expect("SemanticFrame return");

        assert_eq!(returned.appearance().row_count(), 2);
        assert_eq!(returned.meta_frame().model_anchor(), "model:numeric");
    }
}
