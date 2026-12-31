//! A Model declares a principle before it encounters any subjects.
//!
//! The Discriminator checks that declaration once. On each observation it
//! distinguishes a refusal by the Form from evidence against the Seed.
//! A counterexample remains an admitted observation.

use super::{
    FormationError, Inappropriate, MeaningSchema, Model, ModelId, ModelSpec, ModelTable, Row,
    RowRefusal, SeedForce, TypedFormation,
};
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::frame::Grounded;
use crate::collections::dataset::feature::{FeatStruct, FeatValue};

/// The declaration a viable judgment can pass to a Corpus. The Form and
/// the evidence for that judgment remain with the Model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelPrinciple {
    pub spec: ModelSpec,
    pub seed: FeatStruct,
    pub force: SeedForce,
}

/// An invalid declaration cannot judge any observations.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PrincipleRefusal {
    #[error("a Model needs an identity")]
    MissingIdentity,
    #[error("Model {model:?} cannot determine a mark: {reason}")]
    Form {
        model: ModelId,
        reason: FormationError,
    },
    #[error("Model {0:?} has no Seed to judge")]
    MissingSeed(ModelId),
    #[error("Model {model:?} refuses its Seed: {grounds:?}")]
    Seed {
        model: ModelId,
        grounds: Vec<Inappropriate>,
    },
    #[error("Model {model:?} needs a concrete Seed value at {path:?}")]
    IndeterminateSeed { model: ModelId, path: String },
}

/// What a licensed observation says about the declared Seed. A partial
/// observation cannot establish an axiom by leaving its subject unspecified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedVerdict {
    Supports,
    Open { paths: Vec<String> },
    Counterexample { paths: Vec<String> },
    OutsideFocus { paths: Vec<String> },
}

/// Keep what was stated separate from what the Form determined by agreement.
#[derive(Debug)]
pub struct Discrimination<'a> {
    pub model: &'a ModelId,
    pub formation: TypedFormation<'a>,
    pub verdict: SeedVerdict,
}

/// A checked, borrowed declaration. The Seed states the Principle to
/// examine. It never supplies a missing observation.
#[derive(Debug)]
pub struct Discriminator<'a> {
    spec: &'a ModelSpec,
    form: &'a MeaningSchema,
    seed: &'a FeatStruct,
    force: SeedForce,
    tests: Vec<(String, &'a FeatValue)>,
}

impl ModelSpec {
    /// Bind this identity to its Form and Seed. A Seed can
    /// require several values together, including values at nested paths.
    pub fn discriminator<'a>(
        &'a self,
        form: &'a MeaningSchema,
        seed: &'a FeatStruct,
        force: SeedForce,
    ) -> Result<Discriminator<'a>, PrincipleRefusal> {
        if self.id.0.trim().is_empty() {
            return Err(PrincipleRefusal::MissingIdentity);
        }
        form.validate().map_err(|reason| PrincipleRefusal::Form {
            model: self.id.clone(),
            reason,
        })?;
        let mut tests = Vec::new();
        form.propagate(seed)
            .map_err(|grounds| PrincipleRefusal::Seed {
                model: self.id.clone(),
                grounds,
            })?;
        seed_tests(seed, "", &mut tests).map_err(|path| PrincipleRefusal::IndeterminateSeed {
            model: self.id.clone(),
            path,
        })?;
        Ok(Discriminator {
            spec: self,
            form,
            seed,
            force,
            tests,
        })
    }
}

impl Model {
    /// Use this Model's current mark as the principle to examine.
    pub fn discriminator(&self) -> Result<Discriminator<'_>, PrincipleRefusal> {
        let form = self.schema.as_ref().ok_or_else(|| PrincipleRefusal::Form {
            model: self.spec.id.clone(),
            reason: FormationError::MissingForm,
        })?;
        self.spec.discriminator(
            form,
            self.essence
                .as_ref()
                .ok_or_else(|| PrincipleRefusal::MissingSeed(self.spec.id.clone()))?,
            self.seed_force,
        )
    }
}

impl<'a> Discriminator<'a> {
    pub fn model(&self) -> &'a ModelId {
        &self.spec.id
    }

    pub fn spec(&self) -> &'a ModelSpec {
        self.spec
    }

    pub fn form(&self) -> &'a MeaningSchema {
        self.form
    }

    pub fn seed(&self) -> &'a FeatStruct {
        self.seed
    }

    pub fn force(&self) -> SeedForce {
        self.force
    }

    /// A known failure decides a conjunctive Seed even if another path is open.
    pub fn judge<'m>(&self, mark: &'m FeatStruct) -> Result<Discrimination<'m>, FormationError>
    where
        'a: 'm,
    {
        let formation = self.form.determine(mark)?;
        let mut open = Vec::new();
        let mut outside = Vec::new();
        for (path, expected) in &self.tests {
            let meaning = formation.at(path).ok_or_else(|| {
                FormationError::Mark(vec![Inappropriate::Unlicensed { path: path.clone() }])
            })?;
            let Some(value) = meaning.determined else {
                open.push(path.clone());
                continue;
            };
            let subsumed =
                matches!(expected, FeatValue::Text(sort) if meaning.sorts.contains(sort));
            if value != *expected && !subsumed {
                outside.push(path.clone());
            }
        }
        let verdict = match self.force {
            SeedForce::Axiom if !outside.is_empty() => {
                SeedVerdict::Counterexample { paths: outside }
            }
            SeedForce::Focus if !outside.is_empty() => SeedVerdict::OutsideFocus { paths: outside },
            _ if !open.is_empty() => SeedVerdict::Open { paths: open },
            _ => SeedVerdict::Supports,
        };
        Ok(Discrimination {
            model: self.model(),
            formation,
            verdict,
        })
    }

    /// Judge a proposed Seed before forming a Corpus. The judgment borrows
    /// the exact material examined, so edits require a fresh judgment.
    pub fn viability<'t>(
        &'t self,
        material: &'t ModelTable,
    ) -> Result<SeedJudgment<'t>, FormationError>
    where
        'a: 't,
    {
        if self.form != material.form() {
            return Err(FormationError::DifferentForms);
        }
        let verdicts = material
            .rows()
            .iter()
            .map(|row| {
                let mark = FeatStruct::Dict(row.clone());
                Ok(self.judge(&mark)?.verdict)
            })
            .collect::<Result<Vec<_>, FormationError>>()?;
        let viability = if verdicts
            .iter()
            .any(|v| matches!(v, SeedVerdict::Counterexample { .. }))
        {
            SeedViability::Refused
        } else if self.force == SeedForce::Focus && verdicts.contains(&SeedVerdict::Supports) {
            SeedViability::Viable
        } else if verdicts.is_empty()
            || verdicts
                .iter()
                .any(|v| matches!(v, SeedVerdict::Open { .. }))
        {
            SeedViability::Open
        } else if self.force == SeedForce::Focus {
            SeedViability::Unwitnessed
        } else {
            SeedViability::Viable
        };
        Ok(SeedJudgment {
            principle: self,
            material,
            verdicts,
            viability,
        })
    }
}

/// Viability is relative to the supplied material. A focus needs one
/// witness. An axiom needs nonempty, complete support and no counterexample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedViability {
    Viable,
    Refused,
    Open,
    /// Every observation is known to fall outside the proposed focus.
    Unwitnessed,
}

/// The original subjects, their determinations, and the conclusion.
#[derive(Debug)]
pub struct SeedJudgment<'a> {
    principle: &'a Discriminator<'a>,
    material: &'a ModelTable,
    verdicts: Vec<SeedVerdict>,
    viability: SeedViability,
}

impl<'a> Grounded<'a> for SeedJudgment<'_> {
    type Scope = &'a Discriminator<'a>;
    type Ground = &'a ModelTable;

    fn scope(&'a self) -> Self::Scope {
        self.principle
    }

    fn ground(&'a self) -> Self::Ground {
        self.material
    }
}

impl SeedJudgment<'_> {
    pub fn conclusion(&self) -> SeedViability {
        self.viability
    }

    /// Only the Model decides whether the declaration can pass forward.
    /// A refusal leaves every observation and its verdict available here.
    pub fn accepted_principle(&self) -> Result<ModelPrinciple, SeedViability> {
        if self.viability != SeedViability::Viable {
            return Err(self.viability);
        }
        Ok(ModelPrinciple {
            spec: self.principle.spec().clone(),
            seed: self.principle.seed().clone(),
            force: self.principle.force(),
        })
    }

    pub fn evidence(&self) -> impl ExactSizeIterator<Item = (&Row, &SeedVerdict)> {
        self.material.rows().iter().zip(&self.verdicts)
    }

    /// Subjects supporting every determination of the Seed, in observation order.
    pub fn witnesses(&self) -> impl Iterator<Item = &Row> {
        self.evidence()
            .filter_map(|(row, verdict)| matches!(verdict, SeedVerdict::Supports).then_some(row))
    }

    /// The original observed cells of those subjects. Agreement can establish
    /// support without supplying the missing observation in this frame.
    pub fn witness_frame(&self) -> Result<BaseFrame, RowRefusal> {
        let rows: Vec<_> = self.witnesses().collect();
        self.material.appearance_of(rows.iter().copied())
    }

    pub fn at(&self, key: &FeatValue) -> Result<&SeedVerdict, RowRefusal> {
        Ok(&self.verdicts[self.material.position_of(key)?])
    }
}

fn seed_tests<'a>(
    mark: &'a FeatStruct,
    prefix: &str,
    tests: &mut Vec<(String, &'a FeatValue)>,
) -> Result<(), String> {
    let FeatStruct::Dict(entries) = mark else {
        return Err(prefix.into());
    };
    if entries.is_empty() {
        return Err(prefix.into());
    }
    for (key, value) in entries {
        let path = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };
        if key.is_empty() || key.contains('.') {
            return Err(path);
        }
        match value {
            FeatValue::Text(_) | FeatValue::Number(_) | FeatValue::Bool(_) => {
                tests.push((path, value))
            }
            FeatValue::Struct(inner) => seed_tests(inner, &path, tests)?,
            _ => return Err(path),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::{
        core::taxonomy::Taxonomy, corpus::LayerForm, parse_featstruct, MediationRefusal,
        SeedMediator,
    };

    fn form() -> MeaningSchema {
        let sorts = Taxonomy::from_edges(
            [
                ("File", "Entry"),
                ("Directory", "Entry"),
                ("Source", "File"),
            ]
            .map(|(a, b)| (a.into(), b.into())),
        )
        .unwrap();
        MeaningSchema::new()
            .with_taxonomy(sorts)
            .number("id")
            .sort("kind", "Entry")
            .sort("observed", "Entry")
            .agree("kind", "observed")
            .flag("public")
    }

    fn row(id: i64, sort: &str) -> Row {
        Row::from([("id".into(), id.into()), ("observed".into(), sort.into())])
    }

    #[test]
    fn a_counterexample_to_the_axiom_is_outside_the_focus_and_stays_in_the_ground() {
        let spec = ModelSpec::features("files");
        let form = form();
        let seed = parse_featstruct("[kind='File']").unwrap();
        let mut table = ModelTable::define(form.clone(), Some("id")).unwrap();
        table.insert(row(10, "Source")).unwrap();
        table.insert(row(20, "Directory")).unwrap();

        let axiom = spec.discriminator(&form, &seed, SeedForce::Axiom).unwrap();
        let all = axiom.viability(&table).unwrap();
        assert_eq!(all.conclusion(), SeedViability::Refused);
        assert_eq!(
            all.at(&20.into()).unwrap(),
            &SeedVerdict::Counterexample {
                paths: vec!["kind".into()]
            }
        );
        assert!(matches!(
            SeedMediator::new(&all, "kind"),
            Err(MediationRefusal::NotViable(SeedViability::Refused))
        ));

        let model = Model::of_sort("files", form.clone(), "kind", "File").unwrap();
        let focus = model.discriminator().unwrap();
        let some = focus.viability(&table).unwrap();
        assert_eq!(some.conclusion(), SeedViability::Viable);
        assert_eq!(some.at(&10.into()).unwrap(), &SeedVerdict::Supports);
        assert!(matches!(
            some.at(&20.into()),
            Ok(SeedVerdict::OutsideFocus { .. })
        ));
        assert_eq!(
            some.ground().rows(),
            &[row(10, "Source"), row(20, "Directory")]
        );
        assert_eq!(some.scope().model(), &spec.id);
        let mediator = SeedMediator::new(&some, "kind").unwrap();
        assert_eq!(
            mediator.witnesses().collect::<Vec<_>>(),
            vec![&row(10, "Source")]
        );
        assert!(SeedMediator::new(&some, "observed").is_err());
        let layer = LayerForm::from_seed(&mediator).unwrap();
        assert_eq!(layer.licensed(), "File");
        assert!(layer.accepts("Source"));
        assert!(!layer.accepts("Directory"));
        assert_eq!(
            LayerForm::from_form(&form, "kind").unwrap().licensed(),
            "Entry"
        );
    }

    #[test]
    fn a_witness_must_satisfy_the_whole_seed() {
        let spec = ModelSpec::features("public");
        let form = form();
        let seed = FeatStruct::dict(
            [
                ("kind".into(), "File".into()),
                ("public".into(), true.into()),
            ]
            .into(),
        );
        let focus = spec.discriminator(&form, &seed, SeedForce::Focus).unwrap();
        let axiom = spec.discriminator(&form, &seed, SeedForce::Axiom).unwrap();
        let mut table = ModelTable::define(form.clone(), Some("id")).unwrap();
        assert_eq!(
            axiom.viability(&table).unwrap().conclusion(),
            SeedViability::Open
        );
        table.insert(row(1, "Directory")).unwrap();
        assert_eq!(
            focus.viability(&table).unwrap().conclusion(),
            SeedViability::Unwitnessed
        );
        table.insert(row(2, "Source")).unwrap();
        let partial = focus.viability(&table).unwrap();
        assert_eq!(partial.conclusion(), SeedViability::Open);
        assert_eq!(
            partial.at(&2.into()).unwrap(),
            &SeedVerdict::Open {
                paths: vec!["public".into()]
            }
        );
        assert!(SeedMediator::new(&partial, "kind").is_err());
        table.delete(&1.into()).unwrap();
        table
            .update(&2.into(), Row::from([("public".into(), true.into())]))
            .unwrap();
        assert_eq!(
            axiom.viability(&table).unwrap().conclusion(),
            SeedViability::Viable
        );
        table.insert(row(3, "Source")).unwrap();
        assert_eq!(
            axiom.viability(&table).unwrap().conclusion(),
            SeedViability::Open
        );
        let some = focus.viability(&table).unwrap();
        assert_eq!(
            SeedMediator::new(&some, "kind")
                .unwrap()
                .witnesses()
                .count(),
            1
        );
        assert!(matches!(
            SeedMediator::new(&some, "public"),
            Err(MediationRefusal::NoSort(_))
        ));
    }

    #[test]
    fn distinguish_refused_principles_from_inappropriate_observations() {
        let spec = ModelSpec::features("entries");
        let form = form();
        let bad = parse_featstruct("[kind='Missing']").unwrap();
        assert!(matches!(
            spec.discriminator(&form, &bad, SeedForce::Focus),
            Err(PrincipleRefusal::Seed { .. })
        ));
        let empty = FeatStruct::Dict(Row::new());
        assert!(matches!(
            spec.discriminator(&form, &empty, SeedForce::Focus),
            Err(PrincipleRefusal::IndeterminateSeed { .. })
        ));
        let seed = parse_featstruct("[kind='File']").unwrap();
        let broken = form.clone().agree("kind", "missing");
        assert!(matches!(
            spec.discriminator(&broken, &seed, SeedForce::Focus),
            Err(PrincipleRefusal::Form { .. })
        ));
        let rule = spec.discriminator(&form, &seed, SeedForce::Focus).unwrap();
        assert!(matches!(rule.judge(&bad), Err(FormationError::Mark(_))));
        let other = ModelTable::define(MeaningSchema::new().number("id"), Some("id")).unwrap();
        assert!(matches!(
            rule.viability(&other),
            Err(FormationError::DifferentForms)
        ));
        let observed = FeatStruct::Dict(row(1, "Source"));
        let reading = rule.judge(&observed).unwrap();
        let path = reading.formation.at("kind").unwrap();
        assert!(path.stated.is_none());
        assert_eq!(path.determined, Some(&FeatValue::text("Source")));
    }
}
