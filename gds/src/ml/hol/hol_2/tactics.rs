//! Goal refinement and bounded proof search for HOL₂.

use std::{collections::BTreeSet, error::Error};

use crate::ml::hol::{
    hol_0::{list_app_beta_rhs_rule, CoreTheory},
    hol_1::{
        conversion::{align_conversion, implication_operands},
        rewrite::rewrite_left,
        simplify::extend_facts,
        ConvResult, OptionalConvResult, RewriteIndex,
    },
    name::Name,
    rule,
    sequent::Sequent,
    term::{Term, Variable},
    theorem::Theorem,
    types::Type,
};

type GoalResult = Result<ConversionGoal, Box<dyn Error + Send + Sync>>;

/// The result of applying a conversion to a goal.
pub struct ConversionGoal {
    subgoal: Option<Sequent>,
    justification: Theorem,
}

impl ConversionGoal {
    pub fn subgoal(&self) -> Option<&Sequent> {
        self.subgoal.as_ref()
    }

    /// Apply a conversion tactic to the remaining subgoal and compose its justification.
    pub fn then_conversion(
        self,
        core: &CoreTheory,
        convert: impl FnOnce(&Term) -> ConvResult,
    ) -> GoalResult {
        let Some(goal) = &self.subgoal else {
            return Ok(self);
        };
        let next = conv_tac(core, convert, goal)?;
        let justification = if next.subgoal.is_some() {
            rule::trans(&next.justification, &self.justification)?
        } else {
            self.finish(Some(&next.justification))?
        };
        Ok(Self {
            subgoal: next.subgoal,
            justification,
        })
    }

    /// Supply a proof of the remaining subgoal or retrieve a closed goal's proof.
    pub fn finish(&self, proof: Option<&Theorem>) -> ConvResult {
        match (&self.subgoal, proof) {
            (None, None) => Ok(self.justification.clone()),
            (Some(goal), Some(proof)) => {
                check_goal_proof(goal, proof)?;
                Ok(Theorem::eq_mp(&self.justification, proof)?)
            }
            _ => Err("expected one proof for an open subgoal or none for a closed goal".into()),
        }
    }
}

/// Refine a goal through the equality produced by a conversion, as in CONV_TAC.
/// This slice uses a sequent context and supports at most one subgoal.
pub fn conv_tac(
    core: &CoreTheory,
    convert: impl FnOnce(&Term) -> ConvResult,
    goal: &Sequent,
) -> GoalResult {
    let target = goal.conclusion();
    let proof = convert(target)?;
    check_goal_hypotheses(goal, &proof)?;
    if proof.conclusion().alpha_eq(target) {
        let sequent = Sequent::new(proof.hypotheses().iter().cloned(), target.clone())?;
        return Ok(ConversionGoal {
            subgoal: None,
            justification: rule::alpha(&sequent, &proof)?,
        });
    }

    let equality = align_conversion(proof, target)?;
    let (_, right) = equality
        .conclusion()
        .as_equality()
        .ok_or("expected a conversion equality")?;
    let reverse = rule::sym(&equality)?;
    if right == core.truth().conclusion() {
        return Ok(ConversionGoal {
            subgoal: None,
            justification: Theorem::eq_mp(&reverse, core.truth())?,
        });
    }
    Ok(ConversionGoal {
        subgoal: Some(Sequent::new(
            goal.hypotheses().iter().cloned(),
            right.clone(),
        )?),
        justification: reverse,
    })
}

/// Simplify a goal using the supplied rewrite index and the goal's assumptions.
pub fn simp_tac(
    index: &RewriteIndex<'_>,
    goal: &Sequent,
    condition_depth: usize,
    steps: usize,
) -> GoalResult {
    let facts = goal
        .hypotheses()
        .iter()
        .cloned()
        .map(Theorem::assume)
        .collect::<Result<Vec<_>, _>>()?;
    conv_tac(
        index.core(),
        |term| index.simplify(term, &facts, condition_depth, steps),
        goal,
    )
}

pub(in crate::ml::hol) fn check_goal_proof(
    goal: &Sequent,
    proof: &Theorem,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    if !proof.conclusion().alpha_eq(goal.conclusion()) {
        return Err("proof does not establish the goal".into());
    }
    check_goal_hypotheses(goal, proof)
}

fn check_goal_hypotheses(
    goal: &Sequent,
    proof: &Theorem,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    for hypothesis in proof.hypotheses() {
        if goal
            .hypotheses()
            .binary_search_by(|allowed| allowed.alpha_cmp(hypothesis))
            .is_err()
        {
            return Err("proof uses a hypothesis outside the goal context".into());
        }
    }
    Ok(())
}

type Justification<'a> = Box<dyn Fn(&[Theorem]) -> ConvResult + 'a>;

/// A list of subgoals and the inference that reconstructs the original goal.
pub struct GoalRefinement<'a> {
    goal: Sequent,
    subgoals: Vec<Sequent>,
    justify: Justification<'a>,
}

impl GoalRefinement<'_> {
    pub fn goal(&self) -> &Sequent {
        &self.goal
    }

    pub fn subgoals(&self) -> &[Sequent] {
        &self.subgoals
    }

    pub fn finish(&self, proofs: &[Theorem]) -> ConvResult {
        if proofs.len() != self.subgoals.len() {
            return Err("expected one proof per subgoal".into());
        }
        for (goal, proof) in self.subgoals.iter().zip(proofs) {
            check_goal_proof(goal, proof)?;
        }
        let theorem = (self.justify)(proofs)?;
        check_goal_proof(&self.goal, &theorem)?;
        Ok(theorem)
    }
}

impl<'a> GoalRefinement<'a> {
    /// Assemble a refinement whose justification will be checked against the
    /// original goal when the branch proofs are supplied.
    pub(in crate::ml::hol) fn new(
        goal: Sequent,
        subgoals: Vec<Sequent>,
        justify: impl Fn(&[Theorem]) -> ConvResult + 'a,
    ) -> Self {
        Self {
            goal,
            subgoals,
            justify: Box::new(justify),
        }
    }
}

/// Introduce an implication by adding its antecedent to the subgoal context.
pub fn disch_tac<'a>(
    core: &'a CoreTheory,
    goal: &Sequent,
) -> Result<GoalRefinement<'a>, Box<dyn Error + Send + Sync>> {
    let (antecedent, consequent) =
        implication_operands(core, goal.conclusion()).ok_or("expected an implication goal")?;
    let subgoal = Sequent::new(
        goal.hypotheses()
            .iter()
            .cloned()
            .chain([antecedent.clone()]),
        consequent.clone(),
    )?;
    let antecedent = antecedent.clone();
    Ok(GoalRefinement {
        goal: goal.clone(),
        subgoals: vec![subgoal],
        justify: Box::new(move |proofs| {
            core.implication_rules()
                .disch(antecedent.clone(), &proofs[0])
        }),
    })
}

/// Introduce a conjunction by proving both conjuncts in the original context.
pub fn conj_tac<'a>(
    core: &'a CoreTheory,
    goal: &Sequent,
) -> Result<GoalRefinement<'a>, Box<dyn Error + Send + Sync>> {
    let (left, right) =
        conjunction_operands(core, goal.conclusion()).ok_or("expected a conjunction goal")?;
    Ok(GoalRefinement {
        goal: goal.clone(),
        subgoals: vec![
            Sequent::new(goal.hypotheses().iter().cloned(), left.clone())?,
            Sequent::new(goal.hypotheses().iter().cloned(), right.clone())?,
        ],
        justify: Box::new(move |proofs| core.conjunction_rules().conj(&proofs[0], &proofs[1])),
    })
}

fn conjunction_operands<'a>(core: &CoreTheory, term: &'a Term) -> Option<(&'a Term, &'a Term)> {
    let (operator, left, right) = term.as_binary_application()?;
    let (conjunction, _) = core.conjunction_definition().conclusion().as_equality()?;
    (operator == conjunction).then_some((left, right))
}

fn disjunction_operands<'a>(core: &CoreTheory, term: &'a Term) -> Option<(&'a Term, &'a Term)> {
    let (operator, left, right) = term.as_binary_application()?;
    let (disjunction, _) = core.disjunction_definition().conclusion().as_equality()?;
    (operator == disjunction).then_some((left, right))
}

fn introduce_disjunction(
    core: &CoreTheory,
    left: &Term,
    right: &Term,
    proof: &Theorem,
) -> ConvResult {
    let rules = core.implication_rules();
    let implies = rewrite_left(core.implication_definition().conclusion())?;
    let used: BTreeSet<_> = proof
        .hypotheses()
        .iter()
        .chain([left, right])
        .flat_map(Term::free_variables)
        .map(|var| var.name)
        .collect();
    let name = (0..)
        .map(|index| Name::global(format!("disj_result_{index}")))
        .find(|name| !used.contains(name))
        .expect("fresh disjunction result");
    let variable = Variable::new(name, Type::bool());
    let result = Term::variable(variable.clone());
    let left_case = Term::apply_many(implies.clone(), [left.clone(), result.clone()])?;
    let right_case = Term::apply_many(implies.clone(), [right.clone(), result])?;
    let selected = if proof.conclusion().alpha_eq(left) {
        &left_case
    } else {
        &right_case
    };
    let established = rules.mp(&Theorem::assume(selected.clone())?, proof)?;
    let both = rules.disch(left_case, &rules.disch(right_case, &established)?)?;
    let universal = core.universal_rules().gen(variable, &both)?;
    let definition =
        list_app_beta_rhs_rule(core.disjunction_definition(), [left.clone(), right.clone()])?;
    Ok(Theorem::eq_mp(&rule::sym(&definition)?, &universal)?)
}

/// Bounded propositional search with truth, assumptions, conjunction,
/// implication, and disjunction. The budget counts visits across alternatives.
pub fn prove_propositional(
    core: &CoreTheory,
    goal: &Sequent,
    mut steps: usize,
) -> OptionalConvResult {
    search(core, goal, &mut steps, &mut BTreeSet::new())
}

/// Entry point retained for the original implication and conjunction examples.
pub fn prove_imp_conj(core: &CoreTheory, goal: &Sequent, steps: usize) -> OptionalConvResult {
    prove_propositional(core, goal, steps)
}

fn search(
    core: &CoreTheory,
    goal: &Sequent,
    steps: &mut usize,
    active: &mut BTreeSet<Sequent>,
) -> OptionalConvResult {
    *steps = steps
        .checked_sub(1)
        .ok_or("proof search step budget exhausted")?;
    if !active.insert(goal.clone()) {
        return Ok(None);
    }
    let result = search_goal(core, goal, steps, active);
    active.remove(goal);
    result
}

fn search_goal(
    core: &CoreTheory,
    goal: &Sequent,
    steps: &mut usize,
    active: &mut BTreeSet<Sequent>,
) -> OptionalConvResult {
    let target = goal.conclusion();
    if core.truth().conclusion().alpha_eq(target) {
        return Ok(Some(core.truth().clone()));
    }
    let mut facts = Vec::new();
    for hypothesis in goal.hypotheses() {
        extend_facts(core, &mut facts, Theorem::assume(hypothesis.clone())?)?;
    }
    if let Some(fact) = facts.iter().find(|fact| fact.conclusion().alpha_eq(target)) {
        let sequent = Sequent::new(fact.hypotheses().iter().cloned(), target.clone())?;
        return Ok(Some(rule::alpha(&sequent, fact)?));
    }

    let refinement = if implication_operands(core, target).is_some() {
        Some(disch_tac(core, goal)?)
    } else if conjunction_operands(core, target).is_some() {
        Some(conj_tac(core, goal)?)
    } else {
        None
    };
    if let Some(refinement) = refinement {
        if let Some(proofs) = prove_subgoals(core, refinement.subgoals(), steps, active)? {
            return Ok(Some(refinement.finish(&proofs)?));
        }
    } else if let Some((left, right)) = disjunction_operands(core, target) {
        for alternative in [left, right] {
            let subgoal = Sequent::new(goal.hypotheses().iter().cloned(), alternative.clone())?;
            if let Some(proof) = search(core, &subgoal, steps, active)? {
                return Ok(Some(introduce_disjunction(core, left, right, &proof)?));
            }
        }
    }

    for fact in &facts {
        if let Some((left, right)) = disjunction_operands(core, fact.conclusion()) {
            if contains_fact(&facts, left) || contains_fact(&facts, right) {
                continue;
            }
            let goals = [with_hypothesis(goal, left)?, with_hypothesis(goal, right)?];
            let Some(proofs) = prove_subgoals(core, &goals, steps, active)? else {
                continue;
            };
            let definition = list_app_beta_rhs_rule(
                core.disjunction_definition(),
                [left.clone(), right.clone()],
            )?;
            let expanded = Theorem::eq_mp(&definition, fact)?;
            let cases = core.universal_rules().spec(target.clone(), &expanded)?;
            let rules = core.implication_rules();
            let left_case = rules.disch(left.clone(), &proofs[0])?;
            let right_case = rules.disch(right.clone(), &proofs[1])?;
            return Ok(Some(rules.mp(&rules.mp(&cases, &left_case)?, &right_case)?));
        }
        if let Some((antecedent, consequent)) = implication_operands(core, fact.conclusion()) {
            if contains_fact(&facts, consequent) {
                continue;
            }
            let premise = Sequent::new(goal.hypotheses().iter().cloned(), antecedent.clone())?;
            let Some(premise) = search(core, &premise, steps, active)? else {
                continue;
            };
            let established = core.implication_rules().mp(fact, &premise)?;
            if consequent.alpha_eq(target) {
                return Ok(Some(established));
            }
            let extended = with_hypothesis(goal, consequent)?;
            if let Some(proof) = search(core, &extended, steps, active)? {
                return Ok(Some(rule::prove_hyp(&established, &proof)?));
            }
        }
    }
    Ok(None)
}

fn prove_subgoals(
    core: &CoreTheory,
    goals: &[Sequent],
    steps: &mut usize,
    active: &mut BTreeSet<Sequent>,
) -> Result<Option<Vec<Theorem>>, Box<dyn Error + Send + Sync>> {
    let mut proofs = Vec::new();
    for subgoal in goals {
        let Some(proof) = search(core, subgoal, steps, active)? else {
            return Ok(None);
        };
        proofs.push(proof);
    }
    Ok(Some(proofs))
}

fn contains_fact(facts: &[Theorem], term: &Term) -> bool {
    facts.iter().any(|fact| fact.conclusion().alpha_eq(term))
}

fn with_hypothesis(
    goal: &Sequent,
    hypothesis: &Term,
) -> Result<Sequent, Box<dyn Error + Send + Sync>> {
    Ok(Sequent::new(
        goal.hypotheses().iter().chain([hypothesis]).cloned(),
        goal.conclusion().clone(),
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::{
        article_version::ArticleVersion, object_read, object_thms::ObjectThms, object_write,
    };
    use std::path::Path;

    #[test]
    fn propositional_search_replays_disjunction_and_implication_elimination() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories/bool-def/bool-def.art");
        let article = object_read::read_file(path).unwrap();
        let imports = ObjectThms::from_exports(article.exports.values()).unwrap();
        let core = CoreTheory::from_bool_def(&article).unwrap();
        let variable = |name| Term::variable(Variable::new(Name::global(name), Type::bool()));
        let (p, q, r) = (variable("p"), variable("q"), variable("r"));
        let binary = |definition: &Theorem, left: &Term, right: &Term| {
            Term::apply_many(
                rewrite_left(definition.conclusion()).unwrap().clone(),
                [left.clone(), right.clone()],
            )
            .unwrap()
        };
        let imp = |left: &Term, right: &Term| binary(core.implication_definition(), left, right);
        let or = |left: &Term, right: &Term| binary(core.disjunction_definition(), left, right);
        let and = |left: &Term, right: &Term| binary(core.conjunction_definition(), left, right);
        let pq = or(&p, &q);
        let swapped = Sequent::new([], imp(&pq, &or(&q, &p))).unwrap();
        let cases = Sequent::new([], imp(&and(&imp(&p, &r), &imp(&q, &r)), &imp(&pq, &r))).unwrap();
        let assumed = Sequent::new([p.clone()], p.clone()).unwrap();
        let index = RewriteIndex::new(&core, &[]).unwrap();
        assert_eq!(
            simp_tac(&index, &assumed, 0, 1)
                .unwrap()
                .finish(None)
                .unwrap()
                .sequent(),
            &assumed
        );
        let right_intro = Sequent::new([q.clone()], pq).unwrap();
        let cyclic = Sequent::new([imp(&p, &q), imp(&q, &p)], p).unwrap();
        assert!(prove_propositional(&core, &cyclic, 32).unwrap().is_none());

        for goal in [&swapped, &cases, &right_intro] {
            let text = object_write::derive_article(ArticleVersion::V6, &imports, || {
                let core = CoreTheory::from_bool_def(&article)?;
                prove_propositional(&core, goal, 128)?.ok_or_else(|| "expected a proof".into())
            })
            .unwrap();
            let replayed = object_read::read_text(&text).unwrap();
            let proof = &replayed.exports[goal].theorem;
            assert!(proof.axioms().is_empty());
        }
    }

    #[test]
    fn bounded_proof_search_builds_and_replays_conjunction_commutativity() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories/bool-def/bool-def.art");
        let article = object_read::read_file(path).unwrap();
        let imports = ObjectThms::from_exports(article.exports.values()).unwrap();
        let core = CoreTheory::from_bool_def(&article).unwrap();
        let p = Term::variable(Variable::new(Name::global("p"), Type::bool()));
        let q = Term::variable(Variable::new(Name::global("q"), Type::bool()));
        let and = rewrite_left(core.conjunction_definition().conclusion()).unwrap();
        let implies = rewrite_left(core.implication_definition().conclusion()).unwrap();
        let pq = Term::apply_many(and.clone(), [p.clone(), q.clone()]).unwrap();
        let qp = Term::apply_many(and.clone(), [q.clone(), p.clone()]).unwrap();
        let goal = Sequent::new(
            [],
            Term::apply_many(implies.clone(), [pq.clone(), qp.clone()]).unwrap(),
        )
        .unwrap();
        let first = disch_tac(&core, &goal).unwrap();
        assert_eq!(first.subgoals(), &[Sequent::new([pq], qp).unwrap()]);
        let split = conj_tac(&core, &first.subgoals()[0]).unwrap();
        assert_eq!(split.subgoals()[0].conclusion(), &q);
        assert_eq!(split.subgoals()[1].conclusion(), &p);
        assert!(split
            .finish(&[Theorem::assume(q.clone()).unwrap()])
            .is_err());

        assert!(prove_imp_conj(&core, &goal, 3).is_err());
        let unrelated = Sequent::new([p], q).unwrap();
        assert!(prove_imp_conj(&core, &unrelated, 1).unwrap().is_none());
        let text = object_write::derive_article(ArticleVersion::V6, &imports, || {
            let core = CoreTheory::from_bool_def(&article)?;
            prove_imp_conj(&core, &goal, 4)?.ok_or_else(|| "expected a proof".into())
        })
        .unwrap();
        let replayed = object_read::read_text(&text).unwrap();
        assert!(replayed.exports[&goal].theorem.axioms().is_empty());
    }

    #[test]
    fn conversion_tactic_refines_a_goal_and_checks_its_justification() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories/bool-def/bool-def.art");
        let article = object_read::read_file(path).unwrap();
        let imports = ObjectThms::from_exports(article.exports.values()).unwrap();
        let x = Variable::new(Name::global("x"), Type::bool());
        let identity = Term::abstract_over(x.clone(), Term::variable(x));
        let p = Term::variable(Variable::new(Name::global("p"), Type::bool()));
        let q = Term::variable(Variable::new(Name::global("q"), Type::bool()));
        let target = Term::apply(identity.clone(), p.clone()).unwrap();
        let goal = Sequent::new([p.clone()], target).unwrap();
        let beta = |term: &Term| Ok(Theorem::beta_conv(term.clone())?);
        let core = CoreTheory::from_bool_def(&article).unwrap();
        let step = conv_tac(&core, beta, &goal).unwrap();
        assert_eq!(step.subgoal().unwrap().conclusion(), &p);
        assert!(step
            .finish(Some(&Theorem::assume(q.clone()).unwrap()))
            .is_err());
        let foreign = rule::prove_hyp(
            &Theorem::assume(q.clone()).unwrap(),
            &Theorem::axiom(Sequent::new([q], p.clone()).unwrap()),
        )
        .unwrap();
        assert!(conv_tac(&core, beta, &goal)
            .unwrap()
            .finish(Some(&foreign))
            .is_err());

        let recorded = object_write::derive_article(ArticleVersion::V6, &imports, || {
            let core = CoreTheory::from_bool_def(&article)?;
            let premise = Theorem::assume(p.clone())?;
            conv_tac(&core, beta, &goal)?.finish(Some(&premise))
        })
        .unwrap();
        let replayed = object_read::read_text(&recorded).unwrap();
        assert!(replayed
            .exports
            .get(&goal)
            .unwrap()
            .theorem
            .axioms()
            .is_empty());

        let nested = Term::apply(identity.clone(), goal.conclusion().clone()).unwrap();
        let nested_goal = Sequent::new([p.clone()], nested).unwrap();
        let refined = conv_tac(&core, beta, &nested_goal)
            .unwrap()
            .then_conversion(&core, beta)
            .unwrap();
        assert_eq!(refined.subgoal().unwrap().conclusion(), &p);
        let recorded = object_write::derive_article(ArticleVersion::V6, &imports, || {
            let core = CoreTheory::from_bool_def(&article)?;
            let premise = Theorem::assume(p.clone())?;
            conv_tac(&core, beta, &nested_goal)?
                .then_conversion(&core, beta)?
                .finish(Some(&premise))
        })
        .unwrap();
        let replayed = object_read::read_text(&recorded).unwrap();
        assert!(replayed
            .exports
            .get(&nested_goal)
            .unwrap()
            .theorem
            .axioms()
            .is_empty());

        let truth = core.truth().conclusion().clone();
        let inner = Term::apply(identity.clone(), truth).unwrap();
        let goal = Sequent::new([], Term::apply(identity, inner).unwrap()).unwrap();
        let closed = conv_tac(&core, beta, &goal)
            .unwrap()
            .then_conversion(&core, beta)
            .unwrap()
            .then_conversion(&core, |_| panic!("closed goal has no subgoal to convert"))
            .unwrap();
        assert!(closed.subgoal().is_none());
        assert_eq!(closed.finish(None).unwrap().sequent(), &goal);
    }
}
