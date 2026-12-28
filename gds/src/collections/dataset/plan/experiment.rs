//! Plan checks the same contracts for paired and full factorial experiments.
//! The Form licenses values and semantic sorts. The Plan checks column types
//! independently, first on the source and then on each resolved Polars plan.
use super::{
    prepare_model_forced, Admission, JudgmentInput, ModelEssence, PlanError, PlannerError,
    PlannerResult, Refusal,
};
use crate::collections::dataframe::{
    lit,
    pl::{DataType, PolarsError, Schema, SchemaRef, Series},
    GDSDataFrame,
};
use crate::collections::dataset::{
    feature::{
        featstruct::{FeatStruct, FeatValue},
        Feature,
    },
    model::{EdgeTyping, MeaningSchema},
    BaseFrame, Dataset,
};
use std::collections::{BTreeSet, HashSet};

/// Two levels of a single factor, one response per distinct source unit.
/// Additional source columns are allowed. Only declared controls are tested.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExperimentalDesign {
    pub unit: String,
    pub factor: String,
    pub levels: [FeatValue; 2],
    pub controls: Vec<(String, DataType)>,
    pub response: String,
    pub dtype: DataType,
    pub requires: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum DesignError {
    #[error("invalid experimental design: {0}")]
    Invalid(String),
    #[error("{scope} column `{column}` requires {expected:?}, found {actual:?}")]
    Column {
        scope: &'static str,
        column: String,
        expected: DataType,
        actual: Option<DataType>,
    },
    #[error("response `{column}` requires {required}, declared promise is {provided:?}")]
    Sort {
        column: String,
        required: String,
        provided: Option<String>,
    },
    #[error("level {level:?} refused Feature `{}`: {}", refusal.feature, refusal.ground)]
    Refused { level: FeatValue, refusal: Refusal },
    #[error("cannot compare observations: {0}")]
    Evidence(String),
    #[error(transparent)]
    Plan(#[from] PlanError),
    #[error(transparent)]
    Planner(#[from] PlannerError),
    #[error(transparent)]
    Polars(#[from] PolarsError),
}

/// What the Plan can establish before collecting either response.
#[derive(Debug, Clone)]
pub struct TrialReview {
    pub level: FeatValue,
    pub admission: Admission,
    pub output: SchemaRef,
    /// The response Feature's declared sort or atom, independent of the Polars dtype.
    pub provided: Option<String>,
}

impl ExperimentalDesign {
    /// The first level is the baseline. The response names a Feature and its column.
    pub fn paired<T: Into<FeatValue>>(
        unit: &str,
        factor: &str,
        levels: [T; 2],
        response: (&str, DataType),
    ) -> Self {
        Self {
            unit: unit.into(),
            factor: factor.into(),
            levels: levels.map(Into::into),
            controls: Vec::new(),
            response: response.0.into(),
            dtype: response.1,
            requires: None,
        }
    }

    pub fn hold(mut self, column: &str, dtype: DataType) -> Self {
        self.controls.push((column.into(), dtype));
        self
    }

    /// Require a promise at or below this sort in the Model's own taxonomy.
    pub fn requiring(mut self, sort: &str) -> Self {
        self.requires = Some(sort.into());
        self
    }

    /// Declare the unit and response before choosing factors or binding data.
    pub fn factorial(unit: &str, response: (&str, DataType)) -> FactorialDesign {
        FactorialDesign {
            unit: unit.into(),
            response: response.0.into(),
            dtype: response.1,
            controls: Vec::new(),
            requires: None,
            factors: Vec::new(),
            hypotheses: Vec::new(),
            population: None,
            trial_limit: 4096,
        }
    }

    pub(crate) fn as_factorial(&self) -> FactorialDesign {
        let mut d = Self::factorial(&self.unit, (&self.response, self.dtype.clone()))
            .factor(&self.factor, self.levels.clone());
        d.controls.clone_from(&self.controls);
        d.requires.clone_from(&self.requires);
        d
    }
}

/// A finite, ordered domain. The first value is the reference level.
#[derive(Clone, Debug)]
pub struct Factor {
    pub name: String,
    pub levels: Vec<FeatValue>,
}

/// A complete crossing. Missing or inadmissible combinations cannot silently
/// turn this into a fractional design.
#[derive(Clone, Debug)]
pub struct FactorialDesign {
    pub unit: String,
    pub response: String,
    pub dtype: DataType,
    pub controls: Vec<(String, DataType)>,
    pub requires: Option<String>,
    pub factors: Vec<Factor>,
    hypotheses: Vec<String>,
    population: Option<Series>,
    trial_limit: usize,
}

impl FactorialDesign {
    pub fn factor<T: Into<FeatValue>>(
        mut self,
        name: &str,
        levels: impl IntoIterator<Item = T>,
    ) -> Self {
        self.factors.push(Factor {
            name: name.into(),
            levels: levels.into_iter().map(Into::into).collect(),
        });
        self
    }

    pub fn hold(mut self, column: &str, dtype: DataType) -> Self {
        self.controls.push((column.into(), dtype));
        self
    }

    pub fn requiring(mut self, sort: &str) -> Self {
        self.requires = Some(sort.into());
        self
    }

    /// Ask before Fit whether the response stays equal for each unit as
    /// this factor varies, with the other factors fixed.
    pub fn test_invariance(mut self, factor: &str) -> Self {
        self.hypotheses.push(factor.into());
        self
    }

    pub fn hypotheses(&self) -> &[String] {
        &self.hypotheses
    }

    /// Declare the intended population independently of the observations.
    /// E.g. a GQL match on outgoing Links can lose otherwise eligible Nodes.
    pub fn population(mut self, roster: &BaseFrame) -> Result<Self, DesignError> {
        self.population = Some(roster.dataframe().get_column(&self.unit)?);
        Ok(self)
    }

    /// Bound eager trial preparation before allocating the Cartesian product.
    pub fn trial_limit(mut self, limit: usize) -> Self {
        self.trial_limit = limit;
        self
    }

    pub fn trial_count(&self) -> Result<usize, DesignError> {
        use DesignError::Invalid;
        if self.factors.is_empty() {
            return Err(Invalid("declare at least one factor".into()));
        }
        let mut names = BTreeSet::new();
        for name in [&self.unit, &self.response]
            .into_iter()
            .chain(self.controls.iter().map(|(name, _)| name))
            .chain(self.factors.iter().map(|factor| &factor.name))
        {
            if name.is_empty() || !names.insert(name) {
                return Err(Invalid(format!("empty or overlapping role `{name}`")));
            }
        }
        let mut count = 1usize;
        for factor in &self.factors {
            let name = &factor.name;
            let levels = &factor.levels;
            if levels.len() < 2 || levels.iter().collect::<HashSet<_>>().len() != levels.len() {
                return Err(Invalid(format!(
                    "`{name}` needs at least two levels and levels must differ"
                )));
            }
            if !levels.iter().all(|v| {
                matches!(
                    v,
                    FeatValue::Text(_) | FeatValue::Number(_) | FeatValue::Bool(_)
                ) && std::mem::discriminant(v) == std::mem::discriminant(&levels[0])
            }) {
                return Err(Invalid(format!(
                    "factor `{name}` needs scalar levels of one type"
                )));
            }
            count = count
                .checked_mul(levels.len())
                .ok_or_else(|| Invalid("factorial trial count overflows usize".into()))?;
        }
        let mut tested = BTreeSet::new();
        for name in &self.hypotheses {
            if !self.factors.iter().any(|f| f.name == *name) {
                return Err(Invalid(format!("unknown factor `{name}`")));
            }
            if !tested.insert(name) {
                return Err(Invalid(format!("duplicate invariance test for `{name}`")));
            }
        }
        Ok(count)
    }

    /// Check the joint marks, including agreements between factors, before Fit.
    pub(crate) fn treatments(&self, form: &MeaningSchema) -> Result<Vec<FeatStruct>, DesignError> {
        use DesignError::Invalid;
        let count = self.trial_count()?;
        if count > self.trial_limit {
            return Err(Invalid(format!(
                "{count} trials exceed the configured trial_limit of {}",
                self.trial_limit
            )));
        }
        if let Some(issue) = form.issues().first() {
            return Err(Invalid(format!("invalid Model Form: {issue:?}")));
        }
        (0..count)
            .map(|index| {
                let mut n = index;
                let mark = FeatStruct::Dict(
                    self.factors
                        .iter()
                        .map(|f| {
                            let value = f.levels[n % f.levels.len()].clone();
                            n /= f.levels.len();
                            (f.name.clone(), value)
                        })
                        .collect(),
                );
                if let Some(issue) = form.check(&mark).first() {
                    return Err(Invalid(format!("trial {index} {mark:?}: {issue}")));
                }
                Ok(mark)
            })
            .collect()
    }

    pub(crate) fn check(
        &self,
        model: &ModelEssence,
        form: &MeaningSchema,
        input: &GDSDataFrame,
    ) -> Result<(), DesignError> {
        use DesignError::Invalid;
        let source = input.dataframe().schema();
        let unit_type = source
            .get(&self.unit)
            .ok_or_else(|| Invalid(format!("missing unit `{}`", self.unit)))?;
        if !unit_type.is_integer() && *unit_type != DataType::String {
            return Err(Invalid(format!(
                "unit `{}` needs a string or integer identity",
                self.unit
            )));
        }
        for (name, dtype) in &self.controls {
            require_column("source", source, name, dtype)?;
        }
        if let Some(roster) = &self.population {
            let ids = input.get_column(&self.unit)?;
            if ids.dtype() != roster.dtype()
                || roster.is_empty()
                || roster.null_count() > 0
                || roster.n_unique()? != roster.len()
                || !ids
                    .sort(Default::default())?
                    .equals(&roster.sort(Default::default())?)
            {
                return Err(DesignError::Evidence(format!(
                    "source does not match the declared population of `{}`",
                    self.unit
                )));
            }
        }
        for factor in &self.factors {
            if source.contains(&factor.name)
                || model.features.iter().any(|f| {
                    f.feature.name() == Some(&factor.name)
                        || f.feature.added_columns().contains(&factor.name)
                })
            {
                return Err(Invalid(format!(
                    "factor `{}` already has a provider",
                    factor.name
                )));
            }
        }
        let provider = model
            .features
            .iter()
            .find(|f| {
                f.feature.name() == Some(&self.response)
                    && f.feature.added_columns().contains(&self.response)
            })
            .ok_or_else(|| Invalid(format!("expected a Feature producing `{}`", self.response)))?;
        if let Some(required) = &self.requires {
            let need =
                FeatStruct::Dict([(self.response.clone(), FeatValue::text(required))].into());
            let typing = form.type_edge(&self.response, provider.featstruct.as_ref(), Some(&need));
            if !form.admits(&need) || !matches!(typing, EdgeTyping::WellTyped { .. }) {
                return Err(DesignError::Sort {
                    column: self.response.clone(),
                    required: required.clone(),
                    provided: form.sort_said_of(provider.featstruct.as_ref(), &self.response),
                });
            }
        }
        Ok(())
    }

    /// Every intervention is an ordinary marked Feature. The persistence
    /// driver records its declaration, admission and downstream readers.
    pub(crate) fn trial(
        &self,
        model: &ModelEssence,
        form: &MeaningSchema,
        treatment: &FeatStruct,
    ) -> Result<ModelEssence, DesignError> {
        let FeatStruct::Dict(values) = treatment else {
            unreachable!("treatments are dictionaries")
        };
        let mut inputs = Vec::new();
        for factor in &self.factors {
            let name = &factor.name;
            let level = &values[name];
            let expr = match level {
                FeatValue::Text(s) => lit(s.clone()),
                FeatValue::Number(n) => lit(*n).cast(DataType::Int64),
                FeatValue::Bool(b) => lit(*b),
                _ => unreachable!("checked scalar level"),
            };
            let mark = FeatStruct::Dict([(name.clone(), level.clone())].into());
            inputs.push(JudgmentInput::required(Feature::additive(name, expr), mark));
        }
        inputs.extend(model.judgment_inputs());
        let mut prepared = prepare_model_forced(
            model.spec.clone(),
            model.seed.clone(),
            model.seed_force,
            inputs,
            model.model_provenance.clone(),
            Some(form),
        )
        .map_err(|e| DesignError::Invalid(format!("treatment {treatment:?}: {e:?}")))?;
        prepared.seed_feature = model.seed_feature.clone();
        Ok(prepared)
    }
}

impl PlannerResult {
    pub(crate) fn review_trial(
        &self,
        design: &FactorialDesign,
        level: &FeatValue,
        model: &ModelEssence,
        form: &MeaningSchema,
        source: &Dataset,
        providers: &BTreeSet<String>,
    ) -> Result<TrialReview, DesignError> {
        let admission = Admission::from_execution(&self.execution);
        // Ordinary admission can fall back to a source column when a provider
        // is refused. That would sever the declared experiment. Check this
        // before inferring the type of any substituted column.
        if let Some(refusal) = admission
            .refused()
            .iter()
            .find(|r| r.feature == design.response || providers.contains(&r.feature))
        {
            return Err(DesignError::Refused {
                level: level.clone(),
                refusal: refusal.clone(),
            });
        }
        let output = self.downloaded.resolved()?.schema();
        let input = source.table().dataframe().schema();
        require_column(
            "output",
            &output,
            &design.unit,
            input.try_get(&design.unit)?,
        )?;
        for (name, dtype) in &design.controls {
            require_column("output", &output, name, dtype)?;
        }
        require_column("output", &output, &design.response, &design.dtype)?;
        let mark = model
            .features
            .iter()
            .find(|f| f.feature.name() == Some(&design.response))
            .and_then(|f| f.featstruct.as_ref());
        Ok(TrialReview {
            level: level.clone(),
            admission,
            output,
            provided: form.sort_said_of(mark, &design.response),
        })
    }
}

fn require_column(
    scope: &'static str,
    schema: &Schema,
    name: &str,
    expected: &DataType,
) -> Result<(), DesignError> {
    let actual = schema.get(name);
    if actual != Some(expected) {
        return Err(DesignError::Column {
            scope,
            column: name.into(),
            expected: expected.clone(),
            actual: actual.cloned(),
        });
    }
    Ok(())
}
