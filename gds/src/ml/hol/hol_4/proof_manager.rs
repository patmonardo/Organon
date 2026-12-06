//! Named goal refinements and history, following H4's goalTree and Manager.

use crate::ml::hol::{
    hol_0::CoreTheory,
    hol_2::{conv_tac, tactics::check_goal_proof, CaseResult, ConversionGoal, GoalRefinement},
    sequent::Sequent,
    term::Term,
    theorem::Theorem,
};

enum Justification<'a> {
    Refinement(GoalRefinement<'a>),
    Conversion {
        evidence: Theorem,
        refinement: ConversionGoal,
    },
    Theorem(Theorem),
}

/// One tactic application to an open goal, in the order it was applied.
pub struct ProofStep<'a> {
    tactic: String,
    position: usize,
    goal: Sequent,
    justification: Justification<'a>,
}

impl ProofStep<'_> {
    pub fn tactic(&self) -> &str {
        &self.tactic
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn goal(&self) -> &Sequent {
        &self.goal
    }

    pub fn subgoals(&self) -> &[Sequent] {
        match &self.justification {
            Justification::Refinement(refinement) => refinement.subgoals(),
            Justification::Conversion { refinement, .. } => refinement
                .subgoal()
                .map(std::slice::from_ref)
                .unwrap_or_default(),
            Justification::Theorem(_) => &[],
        }
    }

    /// The theorem returned by the conversion before CONV_TAC interpreted it.
    pub fn conversion_evidence(&self) -> Option<&Theorem> {
        match &self.justification {
            Justification::Conversion { evidence, .. } => Some(evidence),
            _ => None,
        }
    }

    pub fn supplied_theorem(&self) -> Option<&Theorem> {
        match &self.justification {
            Justification::Theorem(theorem) => Some(theorem),
            _ => None,
        }
    }

    fn justify(&self, proofs: &[Theorem]) -> CaseResult<Theorem> {
        let theorem = match &self.justification {
            Justification::Refinement(refinement) => refinement.finish(proofs)?,
            Justification::Conversion { refinement, .. } => refinement.finish(proofs.first())?,
            Justification::Theorem(theorem) => theorem.clone(),
        };
        check_goal_proof(&self.goal, &theorem)?;
        Ok(theorem)
    }
}

/// An interactive proof attempt with an ordered frontier of open goals.
/// Undo and redo move through recorded steps without running tactics again.
pub struct ProofSession<'a> {
    initial_goal: Sequent,
    history: Vec<ProofStep<'a>>,
    cursor: usize,
}

impl<'a> ProofSession<'a> {
    pub fn new(goal: Sequent) -> Self {
        Self {
            initial_goal: goal,
            history: Vec::new(),
            cursor: 0,
        }
    }

    pub fn initial_goal(&self) -> &Sequent {
        &self.initial_goal
    }

    pub fn steps(&self) -> &[ProofStep<'a>] {
        &self.history[..self.cursor]
    }

    pub fn open_goals(&self) -> Vec<&Sequent> {
        let mut goals = vec![self.initial_goal()];
        for step in self.steps() {
            goals.splice(step.position..=step.position, step.subgoals());
        }
        goals
    }

    /// Apply a tactic to the goal at the given zero-based frontier position.
    pub fn refine(
        &mut self,
        position: usize,
        tactic: impl Into<String>,
        apply: impl FnOnce(&Sequent) -> CaseResult<GoalRefinement<'a>>,
    ) -> CaseResult<()> {
        let goal = self.open_goal(position)?;
        let refinement = apply(&goal)?;
        if refinement.goal() != &goal {
            return Err("tactic refined a different goal".into());
        }
        self.record(
            position,
            tactic.into(),
            goal,
            Justification::Refinement(refinement),
        );
        Ok(())
    }

    pub fn convert(
        &mut self,
        core: &CoreTheory,
        position: usize,
        tactic: impl Into<String>,
        convert: impl FnOnce(&Term) -> CaseResult<Theorem>,
    ) -> CaseResult<()> {
        self.convert_goal(core, position, tactic, |goal| convert(goal.conclusion()))
    }

    pub(super) fn convert_goal(
        &mut self,
        core: &CoreTheory,
        position: usize,
        tactic: impl Into<String>,
        convert: impl FnOnce(&Sequent) -> CaseResult<Theorem>,
    ) -> CaseResult<()> {
        let goal = self.open_goal(position)?;
        let evidence = convert(&goal)?;
        let refinement = conv_tac(core, |_| Ok(evidence.clone()), &goal)?;
        self.record(
            position,
            tactic.into(),
            goal,
            Justification::Conversion {
                evidence,
                refinement,
            },
        );
        Ok(())
    }

    pub fn close(
        &mut self,
        position: usize,
        tactic: impl Into<String>,
        theorem: Theorem,
    ) -> CaseResult<()> {
        let goal = self.open_goal(position)?;
        check_goal_proof(&goal, &theorem)?;
        self.record(
            position,
            tactic.into(),
            goal,
            Justification::Theorem(theorem),
        );
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        if self.cursor == 0 {
            return false;
        }
        self.cursor -= 1;
        true
    }

    pub fn redo(&mut self) -> bool {
        if self.cursor == self.history.len() {
            return false;
        }
        self.cursor += 1;
        true
    }

    /// Reconstruct the initial theorem from a complete set of tactic steps.
    pub fn finish(&self) -> CaseResult<Theorem> {
        if !self.open_goals().is_empty() {
            return Err("proof session has open goals".into());
        }
        let mut proofs = Vec::new();
        for step in self.steps().iter().rev() {
            // Reverse the frontier replacement: turn the child proofs back
            // into one proof of the parent, in the original goal position.
            let children = step.position..step.position + step.subgoals().len();
            let proof = step.justify(&proofs[children.clone()])?;
            proofs.splice(children, [proof]);
        }
        proofs
            .pop()
            .ok_or_else(|| "proof session has no theorem".into())
    }

    fn open_goal(&self, position: usize) -> CaseResult<Sequent> {
        self.open_goals()
            .get(position)
            .map(|goal| (*goal).clone())
            .ok_or_else(|| "no open goal at that position".into())
    }

    fn record(
        &mut self,
        position: usize,
        tactic: String,
        goal: Sequent,
        justification: Justification<'a>,
    ) {
        self.history.truncate(self.cursor);
        self.history.push(ProofStep {
            tactic,
            position,
            goal,
            justification,
        });
        self.cursor += 1;
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::ml::hol::{
        article_version::ArticleVersion,
        hol_0::PairRules,
        hol_2::conj_tac,
        hol_2::{boolean, conjunction},
        hol_4::{
            ComputationSet, ComputeEvent, ComputeScope, FeedbackEvent, HistoryDirection, Manager,
            OptionDatatype, ProofEvent, ProofOperation, Reduction,
        },
        interpretation::Interpretation,
        name::Name,
        object_read, object_write,
        repository::Repository,
        term::Variable,
        theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
        types::Type,
    };

    #[test]
    fn managed_pair_and_option_proof_replays() -> CaseResult<()> {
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
        let equations: Vec<_> = pairs
            .projection_equations()
            .into_iter()
            .chain(option.case_equations())
            .cloned()
            .collect();
        let compute = ComputationSet::new(&core, &equations)?;

        let source = boolean(&core, true)?;
        let target = boolean(&core, false)?;
        let pair = pairs.mk_pair(source.clone(), target.clone())?;
        let project = pairs.fst(pair)?;
        let first = Term::equality(project.clone(), source.clone())?;
        let binder = Variable::new(Name::global("x"), Type::bool());
        let identity = Term::abstract_over(binder.clone(), Term::variable(binder));
        let case = option.case(source.clone(), identity, option.some(target.clone())?)?;
        let second = Term::equality(case.clone(), target.clone())?;
        let goal = Sequent::new(
            [],
            Term::apply_many(conjunction(&core)?.clone(), [first.clone(), second.clone()])?,
        )?;

        let mut expected_axioms = None;
        let article = object_write::derive_article(ArticleVersion::V6, imports, || {
            let mut observed = Vec::new();
            let mut manager = Manager::new(|event: FeedbackEvent<'_>| {
                use ComputeEvent::{Failed, Finished, Reduced, Started};
                let label = match event {
                    FeedbackEvent::Compute {
                        scope: ComputeScope::ProofGoal { tactic, position },
                        event,
                    } => {
                        assert_eq!(position, 0);
                        match event {
                            Started { step_budget, .. } => {
                                assert_eq!(
                                    step_budget,
                                    if tactic == "budget probe" { 1 } else { 2 }
                                );
                                "compute started"
                            }
                            Reduced {
                                kind: Reduction::Equation,
                                equality,
                            } => {
                                assert_eq!(equality.conclusion().as_equality().unwrap().0, &case);
                                "equation"
                            }
                            Reduced {
                                kind: Reduction::Beta,
                                equality,
                            } => {
                                assert_eq!(equality.conclusion().as_equality().unwrap().1, &target);
                                "beta"
                            }
                            Finished { .. } => "compute finished",
                            Failed { .. } => "compute failed",
                        }
                    }
                    FeedbackEvent::Proof(ProofEvent::Failed {
                        operation:
                            ProofOperation::Convert {
                                tactic: "budget probe",
                                ..
                            },
                        ..
                    }) => "tactic failed",
                    FeedbackEvent::Proof(ProofEvent::Applied { step, open_goals })
                        if step.tactic() == "evaluate option case" =>
                    {
                        assert_eq!(open_goals.len(), 1);
                        assert!(step.conversion_evidence().is_some());
                        "tactic applied"
                    }
                    FeedbackEvent::Proof(ProofEvent::History {
                        direction: HistoryDirection::Redo,
                        moved: true,
                        ..
                    }) => "redo restored",
                    _ => return,
                };
                observed.push(label);
            });
            let mut session = manager.start_proof(goal.clone());
            assert!(manager.finish(&session).is_err());
            manager.refine(&mut session, 0, "conjunction", |goal| conj_tac(&core, goal))?;
            let goals = session.open_goals();
            assert_eq!(goals[0].conclusion(), &first);
            assert_eq!(goals[1].conclusion(), &second);

            let projection = manager.evaluate(&compute, &project, 2)?;
            manager.convert(&mut session, &core, 0, "evaluate FST", |_| Ok(projection))?;
            assert_eq!(
                session.steps()[1]
                    .conversion_evidence()
                    .unwrap()
                    .conclusion(),
                &first
            );
            assert_eq!(session.open_goals()[0].conclusion(), &second);
            assert!(manager.undo(&mut session));
            assert_eq!(session.open_goals().len(), 2);
            let inadmissible = Theorem::assume(first.clone())?;
            assert!(manager
                .close(&mut session, 0, "assume FST result", inadmissible)
                .is_err());
            assert!(manager.redo(&mut session));
            assert_eq!(session.open_goals()[0].conclusion(), &second);

            // Evaluate the entire option equation, leaving a reflexive goal.
            manager.compute_goal(&mut session, &core, 0, "evaluate option case", &compute, 2)?;
            let residual = Term::equality(target.clone(), target.clone())?;
            assert_eq!(session.open_goals()[0].conclusion(), &residual);
            manager.close(
                &mut session,
                0,
                "reflexivity",
                Theorem::refl(target.clone())?,
            )?;
            assert_eq!(manager.finish(&session)?.sequent(), &goal);

            // A failed evaluation must leave both the proof and redo intact.
            assert!(manager.undo(&mut session));
            assert!(manager.undo(&mut session));
            assert!(manager
                .compute_goal(&mut session, &core, 0, "budget probe", &compute, 1)
                .is_err());
            assert_eq!(session.open_goals()[0].conclusion(), &second);
            assert!(manager.redo(&mut session));
            assert_eq!(session.open_goals()[0].conclusion(), &residual);
            assert!(manager.undo(&mut session));
            // Replace the last two steps while keeping the completed pair branch.
            session.convert(&core, 0, "evaluate option term", |_| {
                compute.eval_conv(&case, 2)
            })?;
            assert!(!manager.redo(&mut session));
            assert!(session.open_goals().is_empty());
            let theorem = manager.finish(&session)?;
            assert_eq!(theorem.sequent(), &goal);
            assert_eq!(
                observed,
                [
                    "redo restored",
                    "compute started",
                    "equation",
                    "beta",
                    "compute finished",
                    "tactic applied",
                    "compute started",
                    "equation",
                    "compute failed",
                    "tactic failed",
                    "redo restored",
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
}
