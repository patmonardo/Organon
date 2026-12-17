//! Finite evidence for a full factorial design. A change in a single
//! observation can refute invariance even when the mean effect is zero.
use super::{DesignError, Factor, FactorialDesign};
use crate::collections::dataframe::{
    col, lit,
    pl::{AnyValue, DataType, NamedFrom, Series, NULL},
    when, GDSDataFrame,
};
use crate::collections::dataset::{
    feature::featstruct::{FeatStruct, FeatValue},
    model::MeaningSchema,
    BaseFrame,
};

impl FactorialDesign {
    /// Review the complete assignment table before selecting any Dataset.
    /// Trial numbers are zero-based. The first factor varies fastest.
    pub fn matrix(&self, form: &MeaningSchema) -> Result<BaseFrame, DesignError> {
        if self.factors.iter().any(|f| f.name == "trial") {
            return Err(DesignError::Invalid(
                "trial names the design matrix row".into(),
            ));
        }
        let rows = self.treatments(form)?;
        let mut columns = vec![Series::new(
            "trial".into(),
            (0..rows.len() as u64).collect::<Vec<_>>(),
        )];
        for factor in &self.factors {
            let values: Vec<_> = rows
                .iter()
                .map(|row| {
                    let FeatStruct::Dict(values) = row else {
                        unreachable!()
                    };
                    match &values[&factor.name] {
                        FeatValue::Text(s) => AnyValue::String(s),
                        FeatValue::Number(n) => AnyValue::Int64(*n),
                        FeatValue::Bool(b) => AnyValue::Boolean(*b),
                        _ => unreachable!("checked scalar level"),
                    }
                })
                .collect();
            columns.push(Series::from_any_values(
                factor.name.as_str().into(),
                &values,
                true,
            )?);
        }
        Ok(BaseFrame::of(GDSDataFrame::from_series(columns)?))
    }

    /// Keep the pairing independent of incidental row order and unrelated columns.
    pub(crate) fn align<'a>(
        &self,
        input: &GDSDataFrame,
        trials: impl IntoIterator<Item = &'a GDSDataFrame>,
    ) -> Result<FactorialEvidence, DesignError> {
        use DesignError::Evidence;
        let mut fields = vec![self.unit.as_str()];
        fields.extend(self.controls.iter().map(|(name, _)| name.as_str()));
        let order = |table: &GDSDataFrame, fields: &[&str]| {
            table
                .select_columns(fields)?
                .sort(&[&self.unit], Default::default())
        };
        let source = order(input, &fields)?;
        fields.push(&self.response);
        let mut ids = source.get_column(&self.unit)?;
        if ids.is_empty() || ids.null_count() != 0 || ids.n_unique()? != ids.len() {
            return Err(Evidence(format!(
                "expected nonempty, unique, non-null `{}` identities",
                self.unit
            )));
        }
        let mut responses = Vec::new();
        for (index, trial) in trials.into_iter().enumerate() {
            let sorted = order(trial, &fields)?;
            if !sorted.get_column(&self.unit)?.equals(&ids) {
                return Err(Evidence(format!(
                    "trial {index} changed the population of `{}`",
                    self.unit
                )));
            }
            for (name, _) in &self.controls {
                let original = source.get_column(name)?;
                if original.null_count() != 0
                    || (original.dtype().is_float() && !original.is_finite()?.all())
                    || !sorted.get_column(name)?.equals(&original)
                {
                    return Err(Evidence(format!(
                        "trial {index} cannot establish fixed `{name}`"
                    )));
                }
            }
            responses.push(sorted.get_column(&self.response)?);
        }
        ids.rename("unit".into());
        let mut evidence = FactorialEvidence {
            ids,
            responses,
            factors: self.factors.clone(),
            judgments: Vec::new(),
        };
        evidence.judgments = self
            .hypotheses()
            .iter()
            .map(|name| evidence.invariance(name))
            .collect::<Result<_, _>>()?;
        Ok(evidence)
    }
}

/// Responses in matrix order. Each Series has exactly the same ordered units.
#[derive(Debug)]
pub struct FactorialEvidence {
    ids: Series,
    responses: Vec<Series>,
    factors: Vec<Factor>,
    judgments: Vec<InvarianceReport>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invariance {
    /// Equality on this complete, finite set of comparisons only.
    Supported,
    Refuted,
    Undetermined,
}

#[derive(Debug)]
pub struct InvarianceReport {
    pub factor: String,
    pub verdict: Invariance,
    /// Every tested pair, with both trial numbers and both original responses.
    pub comparisons: BaseFrame,
}

/// Difference of means between the positive and negative halves of the
/// product of the named factors' signs. An interaction is not a coefficient.
#[derive(Debug, PartialEq)]
pub struct FactorialEffect {
    pub factors: Vec<String>,
    pub estimate: f64,
}

impl FactorialEvidence {
    /// The questions specified in the design, in declaration order.
    pub fn judgments(&self) -> &[InvarianceReport] {
        &self.judgments
    }

    /// Return the original typed observations keyed by trial and unit.
    pub fn observations(&self) -> Result<BaseFrame, DesignError> {
        let mut rows = self.responses.iter().enumerate().map(|(index, values)| {
            let mut response = values.clone();
            response.rename("response".into());
            GDSDataFrame::from_series(vec![self.ids.clone(), response])?.with_columns(&[lit(
                index as u64
            )
            .cast(DataType::UInt64)
            .alias("trial")])
        });
        let mut table = rows.next().expect("nonempty design")?;
        for row in rows {
            table.vstack_in_place(&row?)?;
        }
        Ok(BaseFrame::of(table))
    }

    pub(crate) fn pair(&self, a: usize, b: usize) -> Result<BaseFrame, DesignError> {
        let mut baseline = self.responses[a].clone();
        let mut variant = self.responses[b].clone();
        baseline.rename("baseline".into());
        variant.rename("variant".into());
        let pairs = GDSDataFrame::from_series(vec![self.ids.clone(), baseline, variant])?;
        let changed = col("baseline").neq(col("variant"));
        let changed = if self.responses[a].dtype().is_float() {
            when(col("baseline").is_finite().and(col("variant").is_finite()))
                .then(changed)
                .otherwise(lit(NULL).cast(DataType::Boolean))
        } else {
            changed
        };
        Ok(BaseFrame::of(
            pairs.with_columns(&[changed.alias("changed")])?,
        ))
    }

    /// Vary only this factor. Compare all pairs at each setting of the others.
    /// A known counterexample settles the question even with other pairs missing.
    pub fn invariance(&self, factor: &str) -> Result<InvarianceReport, DesignError> {
        let index = self
            .factors
            .iter()
            .position(|f| f.name == factor)
            .ok_or_else(|| DesignError::Invalid(format!("unknown factor `{factor}`")))?;
        let stride: usize = self.factors[..index]
            .iter()
            .map(|f| f.levels.len())
            .product();
        let levels = self.factors[index].levels.len();
        let mut comparisons: Option<GDSDataFrame> = None;
        for a in 0..self.responses.len() {
            let level = a / stride % levels;
            for offset in 1..(levels - level) {
                let b = a + stride * offset;
                let pair = self.pair(a, b)?.dataframe().with_columns(&[
                    lit(a as u64).cast(DataType::UInt64).alias("baseline_trial"),
                    lit(b as u64).cast(DataType::UInt64).alias("variant_trial"),
                ])?;
                if let Some(rows) = &mut comparisons {
                    rows.vstack_in_place(&pair)?;
                } else {
                    comparisons = Some(pair);
                }
            }
        }
        let comparisons = comparisons.expect("at least two levels");
        let changed = comparisons.get_column("changed")?;
        let verdict = if changed.bool()?.any() {
            Invariance::Refuted
        } else if changed.null_count() > 0 {
            Invariance::Undetermined
        } else {
            Invariance::Supported
        };
        Ok(InvarianceReport {
            factor: factor.into(),
            verdict,
            comparisons: BaseFrame::of(comparisons),
        })
    }

    /// All main effects and interactions for a complete two-level study.
    /// Each unit has equal weight. Boolean outcomes use false=0 and true=1.
    /// No imputation, significance test or assertion about unseen units.
    pub fn effects(&self) -> Result<Vec<FactorialEffect>, DesignError> {
        if self.factors.iter().any(|f| f.levels.len() != 2) {
            return Err(DesignError::Invalid(
                "signed factorial effects require two levels per factor".into(),
            ));
        }
        let dtype = self.responses[0].dtype();
        if !dtype.is_primitive_numeric() && dtype != &DataType::Boolean {
            return Err(DesignError::Invalid(
                "effects require numeric or Boolean observations".into(),
            ));
        }
        for (trial, values) in self.responses.iter().enumerate() {
            if values.null_count() != 0 || (dtype.is_float() && !values.is_finite()?.all()) {
                return Err(DesignError::Evidence(format!(
                    "trial {trial} needs complete finite observations for effects"
                )));
            }
        }
        let estimates = if dtype.is_integer() {
            // Keep integer contrasts exact until the final division. Even a
            // one-unit effect above 2^53 must survive a large common offset.
            let mut totals = Vec::with_capacity(self.responses.len());
            for values in &self.responses {
                let total = values
                    .rechunk()
                    .iter()
                    .try_fold(0i128, |sum, v| sum.checked_add(v.extract::<i128>()?))
                    .ok_or_else(|| DesignError::Evidence("integer total exceeds i128".into()))?;
                totals.push(total);
            }
            yates(&mut totals, |a, b| {
                Some((a.checked_add(b)?, b.checked_sub(a)?))
            })?;
            let half = (totals.len() / 2) as f64 * self.ids.len() as f64;
            totals
                .into_iter()
                .map(|total| total as f64 / half)
                .collect::<Vec<_>>()
        } else {
            let mut means = Vec::with_capacity(self.responses.len());
            for values in &self.responses {
                let mean = values
                    .cast(&DataType::Float64)?
                    .mean()
                    .filter(|m| m.is_finite())
                    .ok_or_else(|| DesignError::Evidence("non-finite mean".into()))?;
                means.push(mean);
            }
            yates(&mut means, |a, b| {
                Some((a * 0.5 + b * 0.5, b * 0.5 - a * 0.5))
            })?;
            means.into_iter().map(|v| v * 2.0).collect()
        };
        estimates
            .into_iter()
            .enumerate()
            .skip(1)
            .map(|(mask, estimate)| {
                let factors = self
                    .factors
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(_, f)| f.name.clone())
                    .collect();
                if !estimate.is_finite() {
                    return Err(DesignError::Evidence("non-finite effect estimate".into()));
                }
                Ok(FactorialEffect { factors, estimate })
            })
            .collect()
    }
}

// In-place Yates transform in standard order. At each step, the bit
// for this factor selects the sum or the high-minus-low contrast.
fn yates<T: Copy>(
    values: &mut [T],
    combine: impl Fn(T, T) -> Option<(T, T)>,
) -> Result<(), DesignError> {
    let mut stride = 1;
    while stride < values.len() {
        for block in values.chunks_exact_mut(2 * stride) {
            let (low, high) = block.split_at_mut(stride);
            for (a, b) in low.iter_mut().zip(high) {
                (*a, *b) = combine(*a, *b)
                    .ok_or_else(|| DesignError::Evidence("integer contrast exceeds i128".into()))?;
            }
        }
        stride *= 2;
    }
    Ok(())
}
