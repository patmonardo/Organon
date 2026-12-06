//! Proof refinement by the imported natural-number induction theorem.

use std::collections::BTreeSet;

use crate::ml::hol::{
    hol_0::{conjunction, CoreTheory, NaturalLaws},
    hol_2::{equality, CaseResult, GoalRefinement},
    name::Name,
    rule,
    sequent::Sequent,
    term::{Term, Variable},
    theorem::Theorem,
};

use super::drule;

/// Induct on a leading universally bound natural, or a free natural that
/// does not occur in the goal's hypotheses.
pub fn induct_on_natural<'a>(
    core: &'a CoreTheory,
    laws: &NaturalLaws<'_>,
    variable: &Variable,
    goal: &Sequent,
) -> CaseResult<GoalRefinement<'a>> {
    let universal = core.universal_rules();
    let (body, quantified) = match universal.dest_forall(goal.conclusion()) {
        Some((binder, body)) if binder == variable => (body, true),
        _ if goal.conclusion().free_variables().contains(variable) => (goal.conclusion(), false),
        _ => {
            return Err("induction variable must be the leading binder or free in the goal".into())
        }
    };
    let hypothesis_variables: BTreeSet<_> = goal
        .hypotheses()
        .iter()
        .flat_map(Term::free_variables)
        .collect();
    if !quantified && hypothesis_variables.contains(variable) {
        return Err("free induction variable occurs in a goal hypothesis".into());
    }
    let predicate = Term::abstract_over(variable.clone(), body.clone());
    let induction = drule::ispec(core, predicate.clone(), laws.induction)?;
    let implications = core.implication_rules();
    let (premises, _) = implications.implication_sides(&induction)?;
    let (operator, base, step) = premises
        .as_binary_application()
        .ok_or("expected the natural induction premises")?;
    if operator != conjunction(core)? {
        return Err("expected a conjunction of induction premises".into());
    }

    let used: BTreeSet<_> = hypothesis_variables
        .into_iter()
        .chain(predicate.free_variables())
        .chain([variable.clone()])
        .map(|variable| variable.name)
        .collect();
    let predecessor = (0..)
        .map(|i| Name::global(format!("induction_n_{i}")))
        .find(|name| !used.contains(name))
        .map(|name| Variable::new(name, variable.ty.clone()))
        .expect("fresh induction predecessor");
    let step = universal.spec(
        Term::variable(predecessor.clone()),
        &Theorem::assume(step.clone())?,
    )?;
    let (antecedent, consequent) = implications.implication_sides(&step)?;
    let base_beta = Theorem::beta_conv(base.clone())?;
    let ih_beta = Theorem::beta_conv(antecedent.clone())?;
    let step_beta = Theorem::beta_conv(consequent.clone())?;
    let (raw_ih, ih) = equality(&ih_beta)?;
    let base_goal = Sequent::new(
        goal.hypotheses().iter().cloned(),
        equality(&base_beta)?.1.clone(),
    )?;
    let step_goal = Sequent::new(
        goal.hypotheses().iter().cloned().chain([ih.clone()]),
        equality(&step_beta)?.1.clone(),
    )?;
    let raw_ih = raw_ih.clone();
    let ih = ih.clone();
    let result_variable = if quantified {
        predecessor.clone()
    } else {
        variable.clone()
    };
    Ok(GoalRefinement::new(
        goal.clone(),
        vec![base_goal, step_goal],
        move |proofs| {
            let base = Theorem::eq_mp(&rule::sym(&base_beta)?, &proofs[0])?;
            let mut step = proofs[1].clone();
            if step.hypotheses().iter().any(|term| term.alpha_eq(&ih)) {
                let raw_assumption = Theorem::assume(raw_ih.clone())?;
                let ih_proof = Theorem::eq_mp(&ih_beta, &raw_assumption)?;
                step = rule::prove_hyp(&ih_proof, &step)?;
            }
            let step = Theorem::eq_mp(&rule::sym(&step_beta)?, &step)?;
            let step = implications.disch(raw_ih.clone(), &step)?;
            let step = universal.gen(predecessor.clone(), &step)?;
            let premises = core.conjunction_rules().conj(&base, &step)?;
            let all = implications.mp(&induction, &premises)?;
            let result = universal.spec(Term::variable(result_variable.clone()), &all)?;
            let beta = Theorem::beta_conv(result.conclusion().clone())?;
            let result = Theorem::eq_mp(&beta, &result)?;
            if quantified {
                universal.gen(result_variable.clone(), &result)
            } else {
                Ok(result)
            }
        },
    ))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::ml::hol::{
        article_version::ArticleVersion,
        hol_0::NaturalNumbers,
        hol_1::simplify::{SimpLimits, SimpTrace},
        hol_4::{
            boss::{EvalContext, SimpContext},
            FeedbackEvent, Manager, OperationScope, ProofEvent, SimpEvent,
        },
        interpretation::Interpretation,
        object_read, object_write,
        repository::Repository,
        term::TermKind,
        theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
        types::Type,
    };

    #[test]
    fn managed_induction_proves_recursive_identity_and_replays() -> CaseResult<()> {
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
        let natural = NaturalNumbers::from_theorems(imports)?;
        let laws = NaturalLaws::from_theorems(&core, imports)?;
        let n = Variable::new(Name::global("n"), natural.ty().clone());
        let f = Variable::new(
            Name::global("echo_nat"),
            Type::function(n.ty.clone(), n.ty.clone()),
        );
        let template = Term::variable(f.clone());
        let input = Term::variable(n.clone());
        let zero = natural.zero().clone();
        let successor = natural.mk_suc(input.clone())?;
        let base = Term::equality(Term::apply(template.clone(), zero.clone())?, zero.clone())?;
        let step = Term::equality(
            Term::apply(template.clone(), successor)?,
            natural.mk_suc(Term::apply(template, input.clone())?)?,
        )?;
        let equations = Term::apply_many(conjunction(&core)?.clone(), [base, step])?;
        let mut expected_axioms = None;
        let article = object_write::derive_article(ArticleVersion::V6, imports, || {
            let def = core.new_recursive_fun_definition(&equations, imports)?;
            let echo = Term::constant(def.constant, f.ty.clone());
            let identity =
                Term::equality(Term::apply(echo.clone(), input.clone())?, input.clone())?;
            let abstract_identity = Term::abstract_over(n.clone(), identity.clone());
            let TermKind::Constant(forall, _) = equality(core.universal_definition())?.0.kind()
            else {
                return Err("expected universal quantifier".into());
            };
            let forall = Term::constant(
                forall.clone(),
                Type::function(abstract_identity.ty().clone(), Type::bool()),
            );
            let goal = Sequent::new([], Term::apply(forall, abstract_identity)?)?;
            let laws_by_constructor = drule::conjuncts(&core, &def.equations)?;
            assert_eq!(laws_by_constructor.len(), 2);
            let mut simp = SimpContext::new(&core);
            simp.add_fragment("echo_nat equations", laws_by_constructor.iter().cloned())?;
            let mut eval = EvalContext::new(&core);
            for equation in &laws_by_constructor {
                eval.add_definition(equation)?;
            }
            let twice = natural.mk_suc(natural.mk_suc(zero.clone())?)?;
            let closed = Term::apply(echo.clone(), twice.clone())?;

            let mut saw_induction = false;
            let mut used_hypothesis = false;
            let mut manager = Manager::new(|event: FeedbackEvent<'_>| match event {
                FeedbackEvent::Proof(ProofEvent::Applied { step, open_goals })
                    if step.tactic() == "Induct_on n" =>
                {
                    assert_eq!(open_goals.len(), 2);
                    assert!(open_goals[0].hypotheses().is_empty());
                    let [hypothesis] = open_goals[1].hypotheses() else {
                        panic!("expected an induction hypothesis");
                    };
                    let (left, predecessor) = hypothesis.as_equality().unwrap();
                    assert_eq!(
                        left,
                        &Term::apply(echo.clone(), predecessor.clone()).unwrap()
                    );
                    assert!(predecessor
                        .free_variables()
                        .iter()
                        .all(|variable| variable != &n));
                    saw_induction = true;
                }
                FeedbackEvent::Simplify {
                    scope: OperationScope::ProofGoal { tactic: "simp", .. },
                    event: SimpEvent::Trace(SimpTrace::Rewritten { equality }),
                } if !equality.hypotheses().is_empty() => used_hypothesis = true,
                _ => {}
            });
            let value = eval.eval(&mut manager, &closed, 3)?;
            assert_eq!(equality(&value)?, (&closed, &twice));
            let mut session = manager.start_proof(goal.clone());
            manager.refine(&mut session, 0, "Induct_on n", |goal| {
                induct_on_natural(&core, &laws, &n, goal)
            })?;
            for _ in 0..2 {
                simp.simp(
                    &mut manager,
                    &mut session,
                    0,
                    SimpLimits {
                        steps: 4,
                        condition_depth: 1,
                    },
                )?;
                let open = session.open_goals();
                let (left, right) = open[0].conclusion().as_equality().unwrap();
                assert!(
                    left.alpha_eq(right),
                    "simp should leave a reflexive equality"
                );
                let proof = Theorem::refl(left.clone())?;
                manager.close(&mut session, 0, "reflexivity", proof)?;
            }
            let theorem = manager.finish(&session)?;
            assert!(
                theorem.sequent() == &goal,
                "induction should establish the original goal"
            );
            assert!(saw_induction && used_hypothesis);
            expected_axioms = Some(theorem.axioms().clone());

            let dependent = Sequent::new([identity.clone()], identity)?;
            assert!(induct_on_natural(&core, &laws, &n, &dependent).is_err());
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
