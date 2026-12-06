//! Recover the full predecessor and subtraction laws from OpenTheory definitions.

use super::{
    bool::find_boolean_definition, equal::equation, list_app_beta_rhs_rule, recursion::bind,
    ConstantSpecification, CoreTheory, NaturalNumbers, NaturalOp, NaturalOperations, RuleResult,
};
use crate::ml::hol::{
    name::Name,
    object_thms::ObjectThms,
    rule,
    term::{ConstantProvenance, Term, TermKind, Variable},
    term_subst::TermSubst,
    theorem::Theorem,
    type_subst::TypeSubst,
    types::Type,
};
use crate::ml::hol::{sequent::Sequent, term_match::term_match};

/// The fundamental natural-number theorems from the bundled OpenTheory packages.
pub struct NaturalLaws<'a> {
    pub infinity: &'a Theorem,
    pub cases: &'a Theorem,
    pub induction: &'a Theorem,
    pub recursion: &'a Theorem,
    /// OpenTheory states injectivity as an equality between propositions.
    pub successor_injective: &'a Theorem,
    pub successor_not_zero: &'a Theorem,
}

impl<'a> NaturalLaws<'a> {
    pub fn from_theorems(core: &CoreTheory, imports: &'a ObjectThms) -> RuleResult<Self> {
        let numbers = NaturalNumbers::from_theorems(imports)?;
        let nat = numbers.ty();
        let m = Variable::new(Name::global("m"), nat.clone());
        let n = Variable::new(Name::global("n"), nat.clone());
        let p = Variable::new(Name::global("p"), Type::function(nat.clone(), Type::bool()));
        let x = Term::variable(m.clone());
        let y = Term::variable(n.clone());
        let predicate = Term::variable(p.clone());
        let zero = numbers.zero();
        let sx = numbers.mk_suc(x.clone())?;
        let sy = numbers.mk_suc(y.clone())?;
        let forall = |v, body| bind(core.universal_definition(), v, body);
        let binary = |definition: &Theorem, x, y| -> RuleResult<Term> {
            Ok(Term::apply_many(equation(definition)?.0.clone(), [x, y])?)
        };
        let definition = |name| {
            find_boolean_definition(
                imports
                    .proofs()
                    .filter_map(|(_, proof)| proof.data().theorem().ok()),
                name,
            )
        };
        let lookup = |name, conclusion| -> RuleResult<&'a Theorem> {
            imports
                .peek_thm(&Sequent::new([], conclusion)?)
                .ok_or_else(|| format!("missing OpenTheory natural-number {name} theorem"))?
                .data()
                .theorem()
                .map_err(Into::into)
        };
        let x_is_zero = Term::equality(x.clone(), zero.clone())?;
        let x_is_suc = bind(
            core.existential_definition(),
            n.clone(),
            Term::equality(x.clone(), sy.clone())?,
        )?;
        let cases = forall(m.clone(), binary(&definition("\\/")?, x_is_zero, x_is_suc)?)?;
        let py = Term::apply(predicate.clone(), y.clone())?;
        let step = forall(
            n.clone(),
            binary(
                core.implication_definition(),
                py.clone(),
                Term::apply(predicate.clone(), sy.clone())?,
            )?,
        )?;
        let base = Term::apply(predicate, zero.clone())?;
        let induction = forall(
            p,
            binary(
                core.implication_definition(),
                binary(core.conjunction_definition(), base, step)?,
                forall(n.clone(), py)?,
            )?,
        )?;
        let injective = forall(
            m.clone(),
            forall(
                n,
                Term::equality(Term::equality(sx.clone(), sy)?, Term::equality(x, y)?)?,
            )?,
        )?;
        let negation = definition("~")?;
        let nonzero = forall(
            m,
            Term::apply(
                equation(&negation)?.0.clone(),
                Term::equality(sx, zero.clone())?,
            )?,
        )?;
        let endomap = Type::function(Type::ind(), Type::ind());
        let f = Variable::new(Name::global("f"), endomap.clone());
        let property = |component| -> RuleResult<Term> {
            let name = Name::new(vec!["Function".into()], component);
            let constant = imports
                .peek_const(&name)
                .ok_or_else(|| format!("missing {name}"))?;
            let predicate = Term::constant(
                constant.data().constant()?.clone(),
                Type::function(endomap.clone(), Type::bool()),
            );
            Ok(Term::apply(predicate, Term::variable(f.clone()))?)
        };
        let injective_map = property("injective")?;
        let not_surjective = Term::apply(equation(&negation)?.0.clone(), property("surjective")?)?;
        let infinity = bind(
            core.existential_definition(),
            f,
            binary(core.conjunction_definition(), injective_map, not_surjective)?,
        )?;
        Ok(Self {
            infinity: lookup("infinity", infinity)?,
            cases: lookup("cases", cases)?,
            induction: lookup("induction", induction)?,
            recursion: core.natural_recursion_theorem(imports)?,
            successor_injective: lookup("successor injectivity", injective)?,
            successor_not_zero: lookup("successor nonzero", nonzero)?,
        })
    }
}

/// Prove the full recursive equations of the imported predecessor and subtraction constants.
pub(super) fn recover_arithmetic_laws(
    core: &CoreTheory,
    imports: &ObjectThms,
    numbers: &NaturalNumbers,
    operations: &NaturalOperations,
) -> RuleResult<[Theorem; 2]> {
    let nat = numbers.ty();
    let variable = |name, ty| Variable::new(Name::global(name), ty);
    let m = variable("m", nat.clone());
    let n = variable("n", nat.clone());
    let x = Term::variable(m.clone());
    let y = Term::variable(n.clone());
    let zero = numbers.zero();
    let sy = numbers.mk_suc(y.clone())?;
    let pre = operations.operator(NaturalOp::Predecessor);
    let selected = ConstantSpecification::from_theorems(imports)?;
    let universal = core.universal_rules();
    let conjunction = core.conjunction_rules();

    // PRE's witness is the function with base zero and step (previous, n) ↦ n.
    let pre_step = Term::abstract_over(m.clone(), Term::abstract_over(n.clone(), y.clone()));
    let (witness, base_law, step_law) = recursion_witness(
        core,
        &selected,
        imports,
        numbers,
        zero.clone(),
        pre_step,
        &y,
    )?;
    let pre_laws = conjunction.conj(&base_law, &universal.gen(n.clone(), &step_law)?)?;
    let pre_laws = prove_recorded_specification(core, imports, pre, witness, &pre_laws)?;

    // Recurse on the subtrahend, using natural → natural as the result type.
    let previous = variable("previous", Type::function(nat.clone(), nat.clone()));
    let pre_previous = Term::apply(
        pre.clone(),
        Term::apply(Term::variable(previous.clone()), x.clone())?,
    )?;
    let sub_step = Term::abstract_over(
        previous,
        Term::abstract_over(n.clone(), Term::abstract_over(m.clone(), pre_previous)),
    );
    let identity = Term::abstract_over(m.clone(), x.clone());
    let (by_subtrahend, base_law, step_law) =
        recursion_witness(core, &selected, imports, numbers, identity, sub_step, &y)?;
    let base_law = super::app_beta_rhs_rule(&base_law, x.clone())?;
    let step_law = super::app_beta_rhs_rule(&step_law, x.clone())?;

    // Swap arguments to recover the exact predicate used by the imported subtraction.
    let witness = Term::abstract_over(
        m.clone(),
        Term::abstract_over(
            n.clone(),
            Term::apply_many(by_subtrahend, [y.clone(), x.clone()])?,
        ),
    );
    let witness_refl = Theorem::refl(witness.clone())?;
    let apply = |right| list_app_beta_rhs_rule(&witness_refl, [x.clone(), right]);
    let base = rule::trans(&apply(zero.clone())?, &base_law)?;
    let step = rule::trans(&apply(sy)?, &step_law)?;
    let rewrite_pre = rule::rand(pre.clone(), &rule::sym(&apply(y)?)?)?;
    let step = rule::trans(&step, &rewrite_pre)?;
    let base = universal.gen(m.clone(), &base)?;
    let step = universal.gen(m, &universal.gen(n, &step)?)?;
    let sub_laws = conjunction.conj(&base, &step)?;
    let sub = operations.operator(NaturalOp::Subtract);
    let sub_laws = prove_recorded_specification(core, imports, sub, witness, &sub_laws)?;
    Ok([pre_laws, sub_laws])
}

// Specialize primitive recursion and read the selected witness's two equations.
fn recursion_witness(
    core: &CoreTheory,
    choice: &ConstantSpecification,
    imports: &ObjectThms,
    numbers: &NaturalNumbers,
    base: Term,
    step: Term,
    predecessor: &Term,
) -> RuleResult<(Term, Theorem, Theorem)> {
    let exists = core.natural_recursion_existence(numbers, base, step.clone(), imports)?;
    let selected = choice.select_witness(&exists)?;
    let TermKind::Application(_, witness) = selected.conclusion().kind() else {
        return Err("expected the selected recursion witness".into());
    };
    let clauses = Theorem::eq_mp(
        &Theorem::beta_conv(selected.conclusion().clone())?,
        &selected,
    )?;
    let conjunction = core.conjunction_rules();
    let base_law = conjunction.conjunct1(&clauses)?;
    let step_law = core
        .universal_rules()
        .spec(predecessor.clone(), &conjunction.conjunct2(&clauses)?)?;
    let previous = Term::apply(witness.clone(), predecessor.clone())?;
    let beta = list_app_beta_rhs_rule(&Theorem::refl(step)?, [previous, predecessor.clone()])?;
    Ok((witness.clone(), base_law, rule::trans(&step_law, &beta)?))
}

fn prove_recorded_specification(
    core: &CoreTheory,
    imports: &ObjectThms,
    term: &Term,
    witness: Term,
    witness_laws: &Theorem,
) -> RuleResult<Theorem> {
    let TermKind::Constant(constant, _) = term.kind() else {
        return Err("expected an imported arithmetic constant".into());
    };
    let ConstantProvenance::Definition(body) = constant.provenance() else {
        return Err("expected a recorded arithmetic definition".into());
    };
    let TermKind::Application(select, predicate) = body.kind() else {
        return Err("expected a choice-based arithmetic definition".into());
    };
    let TermKind::Constant(select, _) = select.kind() else {
        return Err("expected a selection constant".into());
    };
    // Find ∀p x. p x ⇒ p (select p), retaining the actual selection symbol.
    let generic = Type::variable(Name::global("A"));
    let p = Variable::new(
        Name::global("p"),
        Type::function(generic.clone(), Type::bool()),
    );
    let x = Variable::new(Name::global("x"), generic.clone());
    let selector = Term::constant(select.clone(), Type::function(p.ty.clone(), generic));
    let pt = Term::variable(p.clone());
    let selection = Term::apply(selector, pt.clone())?;
    let implies = equation(core.implication_definition())?.0;
    let implication = Term::apply_many(
        implies.clone(),
        [
            Term::apply(pt.clone(), Term::variable(x.clone()))?,
            Term::apply(pt, selection)?,
        ],
    )?;
    let forall = core.universal_definition();
    let schema = bind(forall, p.clone(), bind(forall, x, implication)?)?;
    let found = imports
        .proofs()
        .filter_map(|(_, proof)| proof.data().theorem().ok())
        .find(|law| {
            law.hypotheses().is_empty()
                && law.conclusion().type_variables().len() == 1
                && term_match(&schema, law.conclusion()).is_ok()
        })
        .ok_or("missing the OpenTheory selection theorem")?;
    let universal = core.universal_rules();
    let (formal, _) = universal
        .dest_forall(found.conclusion())
        .ok_or("expected a selection predicate")?;
    let types = TypeSubst::match_type(&formal.ty, predicate.ty())?;
    let law = found.subst(&TermSubst::new(types, [])?)?;
    let specialized = universal.spec(witness.clone(), &universal.spec(predicate.clone(), &law)?)?;
    let assertion = Term::apply(predicate.clone(), witness)?;
    let witness = Theorem::eq_mp(&rule::sym(&Theorem::beta_conv(assertion)?)?, witness_laws)?;
    let selected = core.implication_rules().mp(&specialized, &witness)?;
    let (defined, definition) = Theorem::define_const(constant.name().clone(), body.clone())?;
    if &defined != constant {
        return Err("arithmetic definition did not recover the imported constant".into());
    }
    let congruence = rule::rand(predicate.clone(), &rule::sym(&definition)?)?;
    let recovered = Theorem::eq_mp(&congruence, &selected)?;
    Ok(Theorem::eq_mp(
        &Theorem::beta_conv(recovered.conclusion().clone())?,
        &recovered,
    )?)
}
