//! BOSS-style evaluation and simplification with explicit contexts.

use crate::ml::hol::{
    hol_0::{CoreTheory, PairRules},
    hol_1::{conditional::ConditionalRules, simplify::SimpLimits, RewriteIndex},
    hol_2::CaseResult,
    term::{Constant, Term},
    theorem::Theorem,
};

use super::{
    compute::check_equation, ComputationSet, Feedback, Manager, OptionDatatype, ProofSession,
};

/// Checked equations and datatype evaluation policies for the EVAL family.
pub struct EvalContext<'core> {
    core: &'core CoreTheory,
    equations: Vec<Theorem>,
    option_cases: Vec<Constant>,
}

impl<'core> EvalContext<'core> {
    pub fn new(core: &'core CoreTheory) -> Self {
        Self {
            core,
            equations: Vec::new(),
            option_cases: Vec::new(),
        }
    }

    pub fn equations(&self) -> &[Theorem] {
        &self.equations
    }

    /// Register an unconditional defining equation, possibly quantified.
    pub fn add_definition(&mut self, equation: &Theorem) -> CaseResult<()> {
        check_equation(self.core, equation)?;
        self.equations.push(equation.clone());
        Ok(())
    }

    pub fn add_pair(&mut self, pair: &PairRules) {
        self.equations
            .extend(pair.projection_equations().into_iter().cloned());
    }

    pub fn add_option(&mut self, option: &OptionDatatype) {
        let operator = option.case_operator();
        if !self.option_cases.contains(operator) {
            self.option_cases.push(operator.clone());
            self.equations.extend_from_slice(option.case_equations());
        }
    }

    pub fn computation_set(&self) -> CaseResult<ComputationSet<'_>> {
        Ok(ComputationSet::new(self.core, self.equations())?.with_option_cases(&self.option_cases))
    }

    pub fn eval(
        &self,
        manager: &mut Manager<impl Feedback>,
        term: &Term,
        steps: usize,
    ) -> CaseResult<Theorem> {
        manager.evaluate(&self.computation_set()?, term, steps)
    }

    pub fn eval_rule(
        &self,
        manager: &mut Manager<impl Feedback>,
        theorem: &Theorem,
        steps: usize,
    ) -> CaseResult<Theorem> {
        manager.evaluate_rule(&self.computation_set()?, theorem, steps)
    }

    pub fn eval_tac(
        &self,
        manager: &mut Manager<impl Feedback>,
        session: &mut ProofSession<'_>,
        position: usize,
        steps: usize,
    ) -> CaseResult<()> {
        manager.compute_goal(
            session,
            self.core,
            position,
            "EVAL",
            &self.computation_set()?,
            steps,
        )
    }
}

/// A named theorem group in a simplification context.
pub struct SimpFragment {
    pub name: String,
    pub rules: Vec<Theorem>,
}

/// An ordered simpset assembled explicitly for a proof or conversion.
pub struct SimpContext<'core> {
    core: &'core CoreTheory,
    fragments: Vec<SimpFragment>,
}

impl<'core> SimpContext<'core> {
    pub fn new(core: &'core CoreTheory) -> Self {
        Self {
            core,
            fragments: Vec::new(),
        }
    }

    pub fn fragments(&self) -> &[SimpFragment] {
        &self.fragments
    }

    /// Add a group of rewrite equations or conditional equations.
    pub fn add_fragment(
        &mut self,
        name: impl Into<String>,
        rules: impl IntoIterator<Item = Theorem>,
    ) -> CaseResult<()> {
        let name = name.into();
        if self.fragments.iter().any(|fragment| fragment.name == name) {
            return Err(format!("duplicate simplification fragment {name}").into());
        }
        let rules: Vec<_> = rules.into_iter().collect();
        RewriteIndex::new(self.core, &rules)?;
        self.fragments.push(SimpFragment { name, rules });
        Ok(())
    }

    pub fn add_pair(&mut self, pair: &PairRules) -> CaseResult<()> {
        self.add_fragment("pair", pair.projection_equations().into_iter().cloned())
    }

    pub fn add_option(&mut self, option: &OptionDatatype) -> CaseResult<()> {
        self.add_fragment("option", option.case_equations().iter().cloned())
    }

    pub fn add_conditionals(&mut self, conditionals: &ConditionalRules) -> CaseResult<()> {
        self.add_fragment("conditional", conditionals.computation_laws())
    }

    pub fn simp_conv(
        &self,
        manager: &mut Manager<impl Feedback>,
        term: &Term,
        facts: &[Theorem],
        limits: SimpLimits,
    ) -> CaseResult<Theorem> {
        self.with_index(|index| manager.simplify(index, term, facts, limits))
    }

    pub fn simp_rule(
        &self,
        manager: &mut Manager<impl Feedback>,
        theorem: &Theorem,
        limits: SimpLimits,
    ) -> CaseResult<Theorem> {
        self.with_index(|index| manager.simplify_rule(index, theorem, limits))
    }

    /// Simplify the conclusion using the current goal's hypotheses.
    pub fn simp(
        &self,
        manager: &mut Manager<impl Feedback>,
        session: &mut ProofSession<'_>,
        position: usize,
        limits: SimpLimits,
    ) -> CaseResult<()> {
        self.with_index(|index| manager.simplify_goal(session, position, index, limits))
    }

    fn with_index<T>(&self, run: impl FnOnce(&RewriteIndex<'_>) -> CaseResult<T>) -> CaseResult<T> {
        let rules: Vec<_> = self
            .fragments
            .iter()
            .flat_map(|fragment| fragment.rules.iter().cloned())
            .collect();
        run(&RewriteIndex::new(self.core, &rules)?)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::ml::hol::{
        article_version::ArticleVersion,
        hol_1::simplify::SimpTrace,
        hol_2::{boolean, equality},
        hol_4::{
            ComputeEvent, ComputeScope, FeedbackEvent, OperationScope, ProofEvent, Reduction,
            SimpEvent,
        },
        interpretation::Interpretation,
        name::Name,
        object_read, object_write,
        repository::Repository,
        sequent::Sequent,
        term::Variable,
        theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
        types::Type,
    };

    #[test]
    fn simp_uses_local_facts_reports_side_conditions_and_replays() -> CaseResult<()> {
        let repository = Repository::open_source(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories"),
        )?;
        let base = repository.import(
            &mut TheoryGraph::default(),
            &Specification {
                package: PackageId {
                    name: "base".into(),
                    version: vec![1, 221],
                },
                checksum: None,
                imports: Default::default(),
                interpretation: Interpretation::natural(),
            },
        )?;
        let imports = base.article().thms(&NativeTheoryBackend);
        let core = CoreTheory::from_theorems(imports)?;
        let pairs = PairRules::from_theorems(core.universal_rules(), imports)?;
        let conditionals = ConditionalRules::from_theorems(&core, imports)?;
        let variable = |name, ty| Term::variable(Variable::new(Name::global(name), ty));
        let p = variable("P", Type::bool());
        let source = variable("source", Type::ind());
        let target = variable("target", Type::bool());
        let fallback = variable("fallback", Type::ind());
        let pair = pairs.mk_pair(source.clone(), target)?;
        let projection = pairs.fst(pair.clone())?;
        let conditional = conditionals.term(p.clone(), projection.clone(), fallback)?;
        let statement = Term::equality(conditional.clone(), source.clone())?;
        let implies = equality(core.implication_definition())?.0;
        let goal_term = Term::apply_many(implies.clone(), [p.clone(), statement.clone()])?;
        let goal = Sequent::new([], goal_term)?;
        let limits = SimpLimits {
            condition_depth: 2,
            steps: 8,
        };

        let mut expected_axioms = None;
        let article = object_write::derive_article(ArticleVersion::V6, imports, || {
            let mut context = SimpContext::new(&core);
            context.add_conditionals(&conditionals)?;
            // Put a premise on the projection theorem so the trace shows how
            // a conditional rewrite fares with and without the local fact.
            let projection_proof = crate::ml::hol::hol_1::rewr_conv(
                core.universal_rules(),
                pairs.projection_equations()[0],
                &projection,
            )?;
            let guarded = core
                .implication_rules()
                .disch(p.clone(), &projection_proof)?;
            context.add_fragment("guarded projection", [guarded])?;
            assert_eq!(
                context
                    .fragments()
                    .iter()
                    .map(|fragment| fragment.name.as_str())
                    .collect::<Vec<_>>(),
                ["conditional", "guarded projection"]
            );

            let mut observed = Vec::new();
            let mut manager = Manager::new(|event: FeedbackEvent<'_>| {
                let step = match event {
                    FeedbackEvent::Simplify {
                        scope: OperationScope::Standalone,
                        event: SimpEvent::Trace(SimpTrace::ConditionUnproved { condition }),
                    } => {
                        assert_eq!(condition, &p);
                        "unproved"
                    }
                    FeedbackEvent::Simplify {
                        scope:
                            OperationScope::ProofGoal {
                                tactic: "simp",
                                position: 0,
                            },
                        event: SimpEvent::Trace(trace),
                    } => match trace {
                        SimpTrace::EnterConsequent { antecedent } => {
                            assert_eq!(antecedent, &p);
                            "enter"
                        }
                        SimpTrace::ConditionAttempt { condition } => {
                            assert_eq!(condition, &p);
                            "condition"
                        }
                        SimpTrace::ConditionProved { theorem } => {
                            assert_eq!(theorem.conclusion(), &p);
                            assert_eq!(theorem.hypotheses(), std::slice::from_ref(&p));
                            "proved"
                        }
                        SimpTrace::Rewritten { equality: theorem }
                            if equality(theorem).unwrap().0 == &projection =>
                        {
                            "projection"
                        }
                        SimpTrace::LeaveConsequent => "leave",
                        _ => return,
                    },
                    FeedbackEvent::Proof(ProofEvent::Applied { step, open_goals })
                        if step.tactic() == "simp" =>
                    {
                        assert_eq!(open_goals.len(), 1);
                        assert!(step.conversion_evidence().unwrap().hypotheses().is_empty());
                        "applied"
                    }
                    _ => return,
                };
                observed.push(step);
            });
            let unsolved = context.simp_conv(&mut manager, &conditional, &[], limits)?;
            assert_eq!(equality(&unsolved)?, (&conditional, &conditional));

            let mut session = manager.start_proof(goal.clone());
            context.simp(&mut manager, &mut session, 0, limits)?;
            let residual = core
                .implication_rules()
                .disch(p.clone(), &Theorem::refl(source.clone())?)?;
            assert_eq!(session.open_goals()[0], residual.sequent());
            manager.close(
                &mut session,
                0,
                "reflexivity under implication",
                residual.clone(),
            )?;
            let theorem = manager.finish(&session)?;
            assert_eq!(theorem.sequent(), &goal);
            let simplified = context.simp_rule(&mut manager, &theorem, limits)?;
            assert_eq!(simplified.sequent(), residual.sequent());
            assert_eq!(
                observed,
                [
                    "unproved",
                    "enter",
                    "condition",
                    "proved",
                    "projection",
                    "leave",
                    "applied"
                ]
            );
            expected_axioms = Some(theorem.axioms().clone());
            Ok(theorem)
        })?;
        let replayed = object_read::read_text(&article)?;
        assert_eq!(replayed.exports.len(), 1);
        let theorem = &replayed.exports.values().next().unwrap().theorem;
        assert!(theorem.hypotheses().is_empty());
        assert_eq!(theorem.axioms(), &expected_axioms.unwrap());
        Ok(())
    }

    #[test]
    fn eval_family_uses_registered_equations_and_skips_inactive_branches() -> CaseResult<()> {
        let repository = Repository::open_source(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories"),
        )?;
        let base = repository.import(
            &mut TheoryGraph::default(),
            &Specification {
                package: PackageId {
                    name: "base".into(),
                    version: vec![1, 221],
                },
                checksum: None,
                imports: Default::default(),
                interpretation: Interpretation::natural(),
            },
        )?;
        let imports = base.article().thms(&NativeTheoryBackend);
        let core = CoreTheory::from_theorems(imports)?;
        let pairs = PairRules::from_theorems(core.universal_rules(), imports)?;
        let option = OptionDatatype::from_theorems(&core, imports)?;
        let truth = boolean(&core, true)?;
        let binder = Variable::new(Name::global("x"), Type::bool());
        let identity = Term::abstract_over(binder.clone(), Term::variable(binder.clone()));
        let mut expensive = boolean(&core, false)?;
        for _ in 0..6 {
            expensive = Term::apply(identity.clone(), expensive)?;
        }

        let article = object_write::derive_article(ArticleVersion::V6, imports, || {
            let mut context = EvalContext::new(&core);
            context.add_pair(&pairs);
            let some = option.some(truth.clone())?;
            let projection = pairs.fst(pairs.mk_pair(some.clone(), truth.clone())?)?;
            let (constant, def) =
                Theorem::define_const(Name::global("ready_option"), projection.clone())?;
            context.add_definition(&def)?;
            let ready = Term::constant(constant, some.ty().clone());
            let unfolded = context.computation_set()?.eval_conv(&ready, 2)?;
            assert_eq!(equality(&unfolded)?, (&ready, &some));
            context.add_option(&option);
            let term = option.case(expensive.clone(), identity.clone(), ready.clone())?;
            let selected = option.case(expensive.clone(), identity.clone(), some)?;
            let beta = Term::apply(identity.clone(), truth.clone())?;
            let expected = [&ready, &projection, &selected, &beta];

            let strict = ComputationSet::new(&core, context.equations())?;
            assert!(strict.eval_conv(&term, 4).is_err());
            let mut observed = Vec::new();
            let mut manager = Manager::new(|event: FeedbackEvent<'_>| {
                if let FeedbackEvent::Compute {
                    scope,
                    event:
                        ComputeEvent::Reduced {
                            kind,
                            equality: theorem,
                        },
                } = event
                {
                    let (before, _) = equality(theorem).unwrap();
                    let scope = match scope {
                        ComputeScope::Standalone => 0,
                        ComputeScope::TheoremConclusion => 1,
                        ComputeScope::ProofGoal {
                            tactic: "EVAL",
                            position: 0,
                        } => 2,
                        _ => panic!("unexpected evaluation scope"),
                    };
                    observed.push((scope, kind, before.clone()));
                }
            });
            let equation = context.eval(&mut manager, &term, 4)?;
            assert_eq!(equality(&equation)?, (&term, &truth));
            let hypothesis = Theorem::assume(term.clone())?;
            let updated = context.eval_rule(&mut manager, &hypothesis, 4)?;
            assert_eq!(updated.hypotheses(), std::slice::from_ref(&term));
            assert_eq!(updated.conclusion(), &truth);

            let mut session = manager.start_proof(Sequent::new([], term.clone())?);
            context.eval_tac(&mut manager, &mut session, 0, 4)?;
            let proved = manager.finish(&session)?;
            assert_eq!(proved.conclusion(), &term);
            assert!(proved.hypotheses().is_empty());
            let expected_trace: Vec<_> = (0..3)
                .flat_map(|scope| {
                    expected
                        .into_iter()
                        .zip([
                            Reduction::Equation,
                            Reduction::Equation,
                            Reduction::Equation,
                            Reduction::Beta,
                        ])
                        .map(move |(before, kind)| (scope, kind, before.clone()))
                })
                .collect();
            assert_eq!(observed, expected_trace);

            let inactive = Term::abstract_over(binder.clone(), expensive.clone());
            let none = option.case(truth.clone(), inactive, option.none(Type::bool()))?;
            let set = context.computation_set()?;
            assert_eq!(equality(&set.eval_conv(&none, 1)?)?, (&none, &truth));
            let unknown = Term::variable(Variable::new(
                Name::global("unknown"),
                option.option_type(Type::bool()),
            ));
            let stuck = option.case(expensive.clone(), identity.clone(), unknown)?;
            assert_eq!(equality(&set.eval_conv(&stuck, 0)?)?, (&stuck, &stuck));
            Ok(proved)
        })?;
        let replayed = object_read::read_text(&article)?;
        assert_eq!(replayed.exports.len(), 1);
        assert!(replayed
            .exports
            .values()
            .next()
            .unwrap()
            .theorem
            .hypotheses()
            .is_empty());
        Ok(())
    }
}
