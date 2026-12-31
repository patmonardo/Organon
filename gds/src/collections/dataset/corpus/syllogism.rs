//! Accepted annotations witness the licensed sorts above them.

use super::{Corpus, LayerError, LayerValuation, LAYER_VALUE};
use crate::collections::dataframe::{col, JoinType};
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::dag::{closure, roll_up};
use crate::collections::dataset::core::frame::{Syllogism, Synthesis};
use crate::collections::dataset::core::table::Table;
use std::collections::BTreeSet;

impl<'s, 'p> Syllogism<'s, 'p> for Corpus {
    type Mediation = &'p str;
    type Conclusion = bool;
    type InferenceError = LayerError;

    /// Does an accepted annotation witness this sort or one below it?
    fn infer(
        premise: Self::Standing,
        mediation: Self::Mediation,
    ) -> Result<Synthesis<'s, 'p, Self>, Self::InferenceError> {
        premise.check_sort(mediation)?;
        let conclusion = premise.reflection().contains(mediation);
        Ok(Synthesis::new(premise, mediation, conclusion))
    }
}

impl LayerValuation {
    fn check_sort(&self, sort: &str) -> Result<(), LayerError> {
        let form = self.form();
        if !form.taxonomy().contains(sort) {
            return Err(LayerError::UnknownSort(sort.to_owned()));
        }
        if !form.accepts(sort) {
            return Err(LayerError::Frame(format!(
                "`{sort}` falls outside the licensed sort `{}`",
                form.licensed()
            )));
        }
        Ok(())
    }

    /// The accepted spans that witness this sort directly or through a more
    /// specific sort. A licensed but unwitnessed sort yields an empty frame.
    pub fn witnesses(&self, sort: &str) -> Result<BaseFrame, LayerError> {
        self.check_sort(sort)?;
        let cases = Table::new("corpus")
            .text(LAYER_VALUE, self.form().taxonomy().cases(sort))
            .build()?;
        Ok(BaseFrame::of(self.accepted().dataframe().join_on(
            &cases,
            &[LAYER_VALUE],
            JoinType::Semi,
            None,
        )?))
    }

    /// How many accepted annotations of each sort: `(sort, n)`.
    pub fn counts(&self) -> Result<BaseFrame, LayerError> {
        let counts = self
            .accepted()
            .dataframe()
            .group_by_len(&[LAYER_VALUE], Some("n"))?
            .select(&[col(LAYER_VALUE).alias("sort"), col("n")])?
            .sort(
                &["sort"],
                crate::collections::dataframe::PolarsSortMultipleOptions::default(),
            )?;
        Ok(BaseFrame::of(counts))
    }

    /// The counts at every level of the hierarchy, up to the sort the layer licenses:
    /// `(ancestor, n)`, where `n` counts the accepted annotations of that sort or any below
    /// it. An annotation counts once at each level above it, however many routes lead up.
    pub fn rolled_up(&self) -> Result<BaseFrame, LayerError> {
        let edges = self.form().taxonomy().to_frame()?;
        let hierarchy = closure(&edges)?;
        let counts = self.counts()?;
        let rolled = roll_up(&hierarchy, counts.dataframe(), "sort", "n")?;
        let within = Table::new("corpus")
            .text("ancestor", self.form().rules().cases().iter().cloned())
            .build()?;
        let licensed = rolled.join_on(&within, &["ancestor"], JoinType::Semi, None)?;
        Ok(BaseFrame::of(licensed))
    }

    /// The meanings at every level the data supports: the sorts realized and every sort above
    /// them up to the licensed one ([`crate::collections::dataset::model::MeaningSchema::reflect`]).
    pub fn reflection(&self) -> BTreeSet<String> {
        self.form()
            .schema()
            .reflect(&self.realized, LAYER_VALUE)
            .unwrap_or_default()
    }
}
