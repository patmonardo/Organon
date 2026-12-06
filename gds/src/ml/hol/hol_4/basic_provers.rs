//! Goal refinements driven by datatype theorems.

use std::collections::BTreeSet;

use crate::ml::hol::{
    hol_0::{subs_conv, CoreTheory},
    hol_2::{equality, CaseResult, GoalRefinement},
    name::Name,
    rule,
    sequent::Sequent,
    term::{Term, Variable},
    theorem::Theorem,
};

use super::{drule, OptionDatatype};

pub use super::induction::induct_on_natural;

/// Split a free option variable using the imported cases theorem. The
/// constructor replaces the variable in both the goal and its hypotheses.
pub fn option_cases_on<'a>(
    core: &'a CoreTheory,
    option: &OptionDatatype,
    variable: &Variable,
    goal: &Sequent,
) -> CaseResult<GoalRefinement<'a>> {
    let free: BTreeSet<_> = goal
        .hypotheses()
        .iter()
        .chain([goal.conclusion()])
        .flat_map(Term::free_variables)
        .collect();
    if !free.contains(variable) {
        return Err("expected an option variable free in the goal".into());
    }
    let cases = option.cases().ok_or("missing the option cases theorem")?;
    let split = drule::ispec(core, Term::variable(variable.clone()), cases)?;
    let (none, some) = drule::disjuncts(core, split.conclusion())?;
    let predicate = drule::existential_predicate(core, some)?;
    let (ty, _) = predicate
        .ty()
        .as_function()
        .ok_or("expected a witness type")?;
    let witness = (0..)
        .map(|i| Variable::new(Name::global(format!("option_payload_{i}")), ty.clone()))
        .find(|candidate| free.iter().all(|variable| variable.name != candidate.name))
        .expect("fresh option witness");
    let witness_eq = drule::witness_beta(predicate, &witness)?;
    let (_, some_instance) = equality(&witness_eq)?;

    let none_branch = Branch::new(goal, none)?;
    let some_branch = Branch::new(goal, some_instance)?;
    let some = some.clone();
    Ok(GoalRefinement::new(
        goal.clone(),
        vec![none_branch.goal.clone(), some_branch.goal.clone()],
        move |proofs| {
            let none_proof = none_branch.lift(&proofs[0])?;
            let some_proof = some_branch.lift(&proofs[1])?;
            let some_proof =
                drule::choose(core, &witness, &Theorem::assume(some.clone())?, &some_proof)?;
            drule::disj_cases(core, &split, &none_proof, &some_proof)
        },
    ))
}

/// Equalities that transport the original goal into a constructor branch.
struct Branch {
    goal: Sequent,
    conclusion: Theorem,
    hypotheses: Vec<(Term, Theorem)>,
}

impl Branch {
    fn new(goal: &Sequent, constructor_equation: &Term) -> CaseResult<Self> {
        let assumed = Theorem::assume(constructor_equation.clone())?;
        let rewrite = |term: &Term| subs_conv(std::slice::from_ref(&assumed), term.clone());
        let hypotheses = goal
            .hypotheses()
            .iter()
            .map(|term| Ok((term.clone(), rewrite(term)?)))
            .collect::<CaseResult<Vec<_>>>()?;
        let conclusion = rewrite(goal.conclusion())?;
        let subgoals_hypotheses = hypotheses
            .iter()
            .map(|(_, theorem)| Ok(equality(theorem)?.1.clone()))
            .collect::<CaseResult<Vec<_>>>()?;
        Ok(Self {
            goal: Sequent::new(subgoals_hypotheses, equality(&conclusion)?.1.clone())?,
            conclusion,
            hypotheses,
        })
    }

    fn lift(&self, proof: &Theorem) -> CaseResult<Theorem> {
        let mut lifted = proof.clone();
        // Replace the branch's used hypotheses by proofs from the original
        // hypotheses and the constructor equation.
        for (original, rewrite) in &self.hypotheses {
            let (_, specialized) = equality(rewrite)?;
            if !original.alpha_eq(specialized)
                && lifted
                    .hypotheses()
                    .iter()
                    .any(|term| term.alpha_eq(specialized))
            {
                let evidence = Theorem::eq_mp(rewrite, &Theorem::assume(original.clone())?)?;
                lifted = rule::prove_hyp(&evidence, &lifted)?;
            }
        }
        Ok(Theorem::eq_mp(&rule::sym(&self.conclusion)?, &lifted)?)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::ml::hol::{
        article_version::ArticleVersion,
        hol_4::{ComputationSet, FeedbackEvent, Manager, ProofEvent},
        interpretation::Interpretation,
        object_read, object_write,
        repository::Repository,
        theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
        types::Type,
    };

    #[test]
    fn managed_option_cases_replays_and_preserves_context() -> CaseResult<()> {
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
        let option = OptionDatatype::from_theorems(&core, imports)?;
        let compute = ComputationSet::new(&core, option.case_equations())?;
        let var = Variable::new(Name::global("opt"), option.option_type(Type::bool()));
        let opt = Term::variable(var.clone());
        let case = option.case(
            option.none(Type::bool()),
            option.some_operator(Type::bool()),
            opt.clone(),
        )?;
        let statement = Term::equality(case, opt)?;
        let goal = Sequent::new([], statement.clone())?;
        let mut axioms = None;
        let article = object_write::derive_article(ArticleVersion::V6, imports, || {
            let mut saw_split = false;
            let mut manager = Manager::new(|event: FeedbackEvent<'_>| {
                if let FeedbackEvent::Proof(ProofEvent::Applied { step, open_goals }) = event {
                    if step.tactic() == "Cases_on opt" {
                        assert_eq!(open_goals.len(), 2);
                        let (_, none) = open_goals[0].conclusion().as_equality().unwrap();
                        let (_, some) = open_goals[1].conclusion().as_equality().unwrap();
                        assert_eq!(none, &option.none(Type::bool()));
                        assert!(option.dest_some(some).is_some());
                        saw_split = true;
                    }
                }
            });
            let mut session = manager.start_proof(goal.clone());
            manager.refine(&mut session, 0, "Cases_on opt", |goal| {
                option_cases_on(&core, &option, &var, goal)
            })?;
            for name in ["NONE", "SOME"] {
                manager.compute_goal(&mut session, &core, 0, name, &compute, 1)?;
                let (left, right) = equality_goal(session.open_goals()[0])?;
                assert_eq!(left, right);
                let reflexive = Theorem::refl(left.clone())?;
                manager.close(&mut session, 0, "reflexivity", reflexive)?;
            }
            let theorem = manager.finish(&session)?;
            assert!(saw_split);
            assert_eq!(theorem.sequent(), &goal);
            let theorem = core.universal_rules().gen(var.clone(), &theorem)?;
            axioms = Some(theorem.axioms().clone());
            Ok(theorem)
        })?;
        let replayed = object_read::read_text(&article)?;
        assert_eq!(replayed.exports.len(), 1);
        let theorem = &replayed.exports.values().next().unwrap().theorem;
        assert!(theorem.hypotheses().is_empty());
        assert_eq!(theorem.axioms(), &axioms.unwrap());

        // Specialize the hypotheses as well, then restore only those used.
        let collision = Variable::new(Name::global("option_payload_0"), Type::bool());
        let contextual = Sequent::new(
            [statement.clone(), Term::variable(collision.clone())],
            statement.clone(),
        )?;
        let refinement = option_cases_on(&core, &option, &var, &contextual)?;
        let some_goal = &refinement.subgoals()[1];
        assert!(!some_goal.conclusion().free_variables().contains(&collision));
        let proofs = refinement
            .subgoals()
            .iter()
            .map(|goal| Theorem::assume(goal.conclusion().clone()))
            .collect::<Result<Vec<_>, _>>()?;
        let theorem = refinement.finish(&proofs)?;
        assert_eq!(theorem.hypotheses(), &[statement]);
        Ok(())
    }

    fn equality_goal(goal: &Sequent) -> CaseResult<(&Term, &Term)> {
        goal.conclusion()
            .as_equality()
            .ok_or_else(|| "expected an equality goal".into())
    }
}
