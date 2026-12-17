//! Bounded additive Feature declarations for a column of counts. A Form
//! licenses unit marks and optionally a chain of sorts, general first.
//! Sorts describe declared promises and requirements, independent of dtype.
use super::MetaFrame;
use crate::collections::dataframe::{col, lit};
use crate::collections::dataset::{
    feature::{
        featstruct::{FeatStruct, FeatValue},
        Feature,
    },
    model::{FormBuilder, MeaningSchema, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{FormProposal, JudgmentInput, Plan},
};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountSchema {
    pub units: Vec<String>,
    #[serde(default)]
    pub sorts: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Addition {
    pub name: String,
    pub unit: String,
    pub left: String,
    pub right: Addend,
    pub provides: Option<String>,
    /// Applies to each input supplied by another Feature.
    pub requires: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Addend {
    Column(String),
    Constant(i32),
}

fn identifier(name: &str) -> bool {
    name.len() <= 48
        && name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

fn vocabulary(names: &[String]) -> bool {
    names.len() <= 16
        && names.iter().all(|s| identifier(s))
        && names.iter().collect::<BTreeSet<_>>().len() == names.len()
}

impl CountSchema {
    fn build(&self, features: &[Addition]) -> Result<MeaningSchema, String> {
        if !vocabulary(&self.units) || !self.units.iter().any(|unit| unit == "count") {
            return Err(
                "The schema must license the count seed and use up to 16 distinct unit names."
                    .into(),
            );
        }
        if !vocabulary(&self.sorts) {
            return Err("Expected up to 16 distinct sort names.".into());
        }
        let mut builder = FormBuilder::new();
        builder
            .license_atoms("unit", self.units.clone())
            .map_err(|e| e.to_string())?;
        if let Some(root) = self.sorts.first() {
            builder.root_sort(root).map_err(|e| e.to_string())?;
            for pair in self.sorts.windows(2) {
                builder
                    .sort_under(&pair[1], &pair[0])
                    .map_err(|e| e.to_string())?;
            }
            for feature in features {
                builder
                    .license_sort(&feature.name, root)
                    .map_err(|e| e.to_string())?;
            }
        }
        builder.build().map_err(|e| e.to_string())
    }
}

impl MetaFrame {
    /// Compile a proposal independently of its Dataset. Compare schemas on
    /// exactly the same marks. Changing a schema never mutates an earlier fit.
    pub fn prepare_counts(
        features: &[Addition],
        schema: Option<&CountSchema>,
        previous: Option<&CountSchema>,
        plan: Plan,
    ) -> Result<(Self, Option<FormProposal>), String> {
        // Sixteen additions of widened i32 inputs fit i64 even with doubling.
        if !(1..=16).contains(&features.len()) {
            return Err("Expected 1–16 Features.".into());
        }
        if previous.is_some() && schema.is_none() {
            return Err("A revision requires a candidate schema.".into());
        }
        let mut names = BTreeSet::from(["value"]);
        for f in features {
            if !identifier(&f.name)
                || !identifier(&f.unit)
                || f.name == "unit"
                || !names.insert(&f.name)
            {
                return Err("Use distinct Feature names and simple unit identifiers. The names value and unit are reserved.".into());
            }
        }
        let read = |name: &str| {
            names
                .contains(name)
                .then(|| col(name))
                .ok_or_else(|| format!("Unknown Feature input {name:?}"))
        };
        let mut marks = Vec::new();
        for f in features {
            let mut attrs = [("unit".into(), FeatValue::text(&f.unit))]
                .into_iter()
                .collect::<std::collections::BTreeMap<_, _>>();
            if let Some(sort) = &f.provides {
                if !identifier(sort) {
                    return Err("Invalid provided sort".into());
                }
                attrs.insert(f.name.clone(), FeatValue::text(sort));
            }
            let mut inputs = vec![f.left.as_str()];
            let right = match &f.right {
                Addend::Column(name) => {
                    inputs.push(name);
                    read(name)?
                }
                Addend::Constant(n) => lit(i64::from(*n)),
            };
            if let Some(sort) = &f.requires {
                if !identifier(sort) {
                    return Err("Invalid required sort".into());
                }
                inputs.retain(|n| *n != "value");
                if inputs.is_empty() {
                    return Err(format!("{} requires a sort but reads no Feature", f.name));
                }
                for input in inputs {
                    attrs.insert(input.into(), FeatValue::text(sort));
                }
            }
            if schema.is_none() && attrs.len() > 1 {
                return Err("Typed Features require a schema.".into());
            }
            marks.push(JudgmentInput::required(
                Feature::additive(&f.name, read(&f.left)? + right),
                FeatStruct::Dict(attrs),
            ));
        }
        let mut frame = Self::build(
            ModelSpec {
                id: ModelId("counts".into()),
                kind: ModelKind::FeatureModel,
                input: ModelView::Features,
                output: ModelView::Features,
                description: None,
            },
            Some(FeatStruct::Dict(
                [("unit".into(), FeatValue::text("count"))].into(),
            )),
            marks,
            plan,
        )
        .map_err(|e| e.to_string())?;
        let mut revision = None;
        if let Some(candidate) = schema {
            let candidate = candidate.build(features)?;
            if let Some(old) = previous {
                let original = frame.clone().with_schema(old.build(features)?);
                revision = Some(
                    original
                        .propose_form(&candidate)
                        .map_err(|e| e.to_string())?,
                );
            }
            frame = frame.with_schema(candidate);
        }
        Ok((frame, revision))
    }
}
