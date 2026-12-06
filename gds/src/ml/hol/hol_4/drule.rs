//! Derived inferences used by H4-style tactics.

use crate::ml::hol::{
    hol_0::{list_app_beta_rhs_rule, CoreTheory},
    hol_1::theorem_match::{specialize_for_match, try_instantiate_part},
    hol_2::{equality, CaseResult},
    rule,
    term::{Term, TermKind, Variable},
    term_subst::TermSubst,
    theorem::Theorem,
    type_subst::TypeSubst,
    types::Type,
};

/// Split a theorem's outer conjunctions into checked theorems in source order.
pub fn conjuncts(core: &CoreTheory, theorem: &Theorem) -> CaseResult<Vec<Theorem>> {
    let conjunction = equality(core.conjunction_definition())?.0;
    let rules = core.conjunction_rules();
    let mut pending = vec![theorem.clone()];
    let mut result = Vec::new();
    while let Some(theorem) = pending.pop() {
        if matches!(theorem.conclusion().as_binary_application(),
            Some((operator, _, _)) if operator == conjunction)
        {
            pending.push(rules.conjunct2(&theorem)?);
            pending.push(rules.conjunct1(&theorem)?);
        } else {
            result.push(theorem);
        }
    }
    Ok(result)
}

/// Instantiate the binder's type and then specialize the universal theorem.
pub fn ispec(core: &CoreTheory, term: Term, theorem: &Theorem) -> CaseResult<Theorem> {
    let universal = core.universal_rules();
    let (binder, _) = universal
        .dest_forall(theorem.conclusion())
        .ok_or("expected a universally quantified theorem")?;
    let types = TypeSubst::match_type(&binder.ty, term.ty())?;
    let theorem = theorem.subst(&TermSubst::new(types, [])?)?;
    universal.spec(term, &theorem)
}

/// Specialize leading quantifiers, then match a selected part of the conclusion.
/// The selected term must be free in the specialized conclusion.
pub fn part_match(
    core: &CoreTheory,
    select: impl Fn(&Term) -> CaseResult<&Term>,
    theorem: &Theorem,
    target: &Term,
) -> CaseResult<Theorem> {
    let (specialized, _) = specialize_for_match(core.universal_rules(), theorem, [target])?;
    try_instantiate_part(&specialized, target, |theorem| select(theorem.conclusion()))?
        .map(|(theorem, _)| theorem)
        .ok_or_else(|| "the selected part of the theorem does not match".into())
}

/// Match the antecedent of a universally quantified implication to a proved
/// premise. Rebind the original quantified variables that occur only in its
/// consequent, preserving their order and the hypotheses of both proofs.
pub fn match_mp(
    core: &CoreTheory,
    implication: &Theorem,
    premise: &Theorem,
) -> CaseResult<Theorem> {
    let universal = core.universal_rules();
    let rules = core.implication_rules();
    let avoid = premise.hypotheses().iter().chain([premise.conclusion()]);
    let (specialized, opened) = specialize_for_match(universal, implication, avoid)?;
    let (antecedent, consequent) = rules.implication_sides(&specialized)?;
    let antecedent_vars = antecedent.free_variables();
    let consequent_vars = consequent.free_variables();
    let (matched, substitution) =
        try_instantiate_part(&specialized, premise.conclusion(), |theorem| {
            Ok(rules.implication_sides(theorem)?.0)
        })?
        .ok_or("the implication antecedent does not match the proved premise")?;
    let mut result = rules.mp(&matched, premise)?;
    for variable in opened.into_iter().rev() {
        if consequent_vars.contains(&variable) && !antecedent_vars.contains(&variable) {
            let variable = substitution.apply_variable(&variable).unwrap_or(variable);
            result = universal.gen(variable, &result)?;
        }
    }
    Ok(result)
}

/// Join two proofs of the same conclusion under the two disjuncts.
pub fn disj_cases(
    core: &CoreTheory,
    disjunction: &Theorem,
    left_case: &Theorem,
    right_case: &Theorem,
) -> CaseResult<Theorem> {
    let (left, right) = disjuncts(core, disjunction.conclusion())?;
    if !left_case.conclusion().alpha_eq(right_case.conclusion()) {
        return Err("case proofs must establish the same conclusion".into());
    }
    let expanded =
        list_app_beta_rhs_rule(core.disjunction_definition(), [left.clone(), right.clone()])?;
    let expanded = Theorem::eq_mp(&expanded, disjunction)?;
    let elimination = core
        .universal_rules()
        .spec(left_case.conclusion().clone(), &expanded)?;
    let implications = core.implication_rules();
    let left_case = implications.disch(left.clone(), left_case)?;
    let right_case = implications.disch(right.clone(), right_case)?;
    implications.mp(&implications.mp(&elimination, &left_case)?, &right_case)
}

/// Eliminate an existential by discharging the branch's witness hypothesis.
pub fn choose(
    core: &CoreTheory,
    witness: &Variable,
    existence: &Theorem,
    branch: &Theorem,
) -> CaseResult<Theorem> {
    let predicate = existential_predicate(core, existence.conclusion())?;
    let beta = witness_beta(predicate, witness)?;
    let (application, hypothesis) = equality(&beta)?;
    if existence
        .hypotheses()
        .iter()
        .chain([existence.conclusion(), branch.conclusion()])
        .chain(
            branch
                .hypotheses()
                .iter()
                .filter(|term| !term.alpha_eq(hypothesis)),
        )
        .any(|term| term.free_variables().contains(witness))
    {
        return Err("existential witness must be fresh outside its branch hypothesis".into());
    }

    let assume_app = Theorem::assume(application.clone())?;
    let assume_body = Theorem::eq_mp(&beta, &assume_app)?;
    let branch = if branch
        .hypotheses()
        .iter()
        .any(|term| term.alpha_eq(hypothesis))
    {
        rule::prove_hyp(&assume_body, branch)?
    } else {
        branch.clone()
    };
    let implications = core.implication_rules();
    let universal = core.universal_rules();
    let implication = implications.disch(application.clone(), &branch)?;
    let for_witness = universal.gen(witness.clone(), &implication)?;

    let definition = core.existential_definition();
    let operator_type = TypeSubst::match_type(
        equality(definition)?.0.ty(),
        &Type::function(predicate.ty().clone(), Type::bool()),
    )?;
    let definition = definition.subst(&TermSubst::new(operator_type, [])?)?;
    let expansion = list_app_beta_rhs_rule(&definition, [predicate.clone()])?;
    let expanded = Theorem::eq_mp(&expansion, existence)?;
    let elimination = universal.spec(branch.conclusion().clone(), &expanded)?;
    implications.mp(&elimination, &for_witness)
}

pub(super) fn disjuncts<'t>(core: &CoreTheory, term: &'t Term) -> CaseResult<(&'t Term, &'t Term)> {
    let (operator, left, right) = term
        .as_binary_application()
        .ok_or("expected a disjunction")?;
    if operator != equality(core.disjunction_definition())?.0 {
        return Err("expected a disjunction".into());
    }
    Ok((left, right))
}

pub(super) fn existential_predicate<'t>(core: &CoreTheory, term: &'t Term) -> CaseResult<&'t Term> {
    let TermKind::Application(operator, predicate) = term.kind() else {
        return Err("expected an existential binder".into());
    };
    let head = equality(core.existential_definition())?.0;
    if !matches!((operator.kind(), head.kind()),
        (TermKind::Constant(actual, _), TermKind::Constant(expected, _)) if actual == expected)
        || !matches!(predicate.kind(), TermKind::Abstraction(..))
    {
        return Err("expected an existential binder".into());
    }
    Ok(predicate)
}

pub(super) fn witness_beta(predicate: &Term, witness: &Variable) -> CaseResult<Theorem> {
    Ok(Theorem::beta_conv(Term::apply(
        predicate.clone(),
        Term::variable(witness.clone()),
    )?)?)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::ml::hol::{
        article_version::ArticleVersion,
        hol_0::{NaturalNumerals, PairRules},
        hol_1::rewr_conv,
        hol_4::{FeedbackEvent, Manager},
        interpretation::Interpretation,
        name::Name,
        object_read, object_write,
        repository::Repository,
        sequent::Sequent,
        theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
    };

    fn lhs(term: &Term) -> CaseResult<&Term> {
        term.as_equality()
            .map(|(left, _)| left)
            .ok_or_else(|| "expected an equation".into())
    }

    #[test]
    fn matching_preserves_context_and_generalizes_the_unmatched_component() -> CaseResult<()> {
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
        let universal = core.universal_rules();
        let implications = core.implication_rules();
        let pairs = PairRules::from_theorems(universal, imports)?;
        let numerals = NaturalNumerals::from_theorems(imports)?;
        let two = numerals.mk_nat(2)?;
        let a = Type::variable(Name::global("A"));
        let b = Type::variable(Name::global("B"));
        let x = Variable::new(Name::global("x"), a.clone());
        let y = Variable::new(Name::global("y"), b.clone());
        let tx = Term::variable(x.clone());
        let ty = Term::variable(y.clone());
        let formal_pair = pairs.mk_pair(tx.clone(), ty.clone())?;
        let fixed = Term::variable(Variable::new(Name::global("match_1"), b));
        let premise_hypothesis = Term::equality(fixed.clone(), fixed.clone())?;
        let equation = pairs.projection_equations()[0];

        let article = object_write::derive_article(ArticleVersion::V6, imports, || {
            let projected = pairs.fst(pairs.mk_pair(two.clone(), fixed.clone())?)?;
            let specialized = part_match(&core, lhs, equation, &projected)?;
            assert!(equality(&specialized)?.0.alpha_eq(&projected));
            assert!(equality(&specialized)?.1.alpha_eq(&two));

            // A type variable occurring in a hypothesis is rigid, even
            // when the hypothesis's term variable is outside the match.
            let q = Term::variable(Variable::new(Name::global("q"), a.clone()));
            let protected = implications.add_asm(Term::equality(q.clone(), q)?, equation)?;
            assert!(part_match(&core, lhs, &protected, &projected).is_err());

            // A free term variable in a hypothesis is also rigid.
            let formal_projection = pairs.fst(formal_pair.clone())?;
            let fixed_projection = pairs.fst(pairs.mk_pair(tx.clone(), fixed.clone())?)?;
            let open = rewr_conv(universal, equation, &formal_projection)?;
            let open = implications.add_asm(Term::equality(tx.clone(), tx.clone())?, &open)?;
            assert!(part_match(&core, lhs, &open, &fixed_projection).is_ok());
            assert!(part_match(&core, lhs, &open, &projected).is_err());

            let pair_reflexivity = Theorem::refl(formal_pair.clone())?;
            let rule =
                implications.disch(Term::equality(tx.clone(), tx.clone())?, &pair_reflexivity)?;
            let rule = universal.gen(x.clone(), &universal.gen(y.clone(), &rule)?)?;
            let premise =
                implications.add_asm(premise_hypothesis.clone(), &Theorem::refl(two.clone())?)?;
            let result = match_mp(&core, &rule, &premise)?;
            let expected_pair = pairs.mk_pair(two.clone(), ty.clone())?;
            let expected = universal.gen(y.clone(), &Theorem::refl(expected_pair)?)?;
            assert!(result.conclusion().alpha_eq(expected.conclusion()));
            assert!(result.hypotheses() == std::slice::from_ref(&premise_hypothesis));
            let (remaining, _) = universal.dest_forall(result.conclusion()).unwrap();
            assert_ne!(&remaining.name, &Name::global("match_1"));

            let mut manager = Manager::new(|_: FeedbackEvent<'_>| {});
            let mut proof = manager.start_proof(Sequent::new(
                [premise_hypothesis.clone()],
                expected.conclusion().clone(),
            )?);
            manager.close(&mut proof, 0, "MATCH_MP", result)?;
            manager.finish(&proof)
        })?;
        let replayed = object_read::read_text(&article)?;
        assert_eq!(replayed.exports.len(), 1);
        let proof = &replayed.exports.values().next().unwrap().theorem;
        assert_eq!(proof.hypotheses().len(), 1);
        assert!(proof.hypotheses()[0].alpha_eq(&premise_hypothesis));
        assert!(universal.dest_forall(proof.conclusion()).is_some());
        Ok(())
    }
}
