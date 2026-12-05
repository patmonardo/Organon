//! Proof-producing term conversions studied from HOL Light.

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
};

use super::{
    hol_0::{alpha_link_conv, app_beta_rhs_rule, CoreTheory, UniversalRules},
    name::Name,
    rule,
    term::{Constant, Term, TermKind, Variable},
    term_match::term_match_with_fixed,
    theorem::Theorem,
};

type ConvResult = Result<Theorem, Box<dyn Error + Send + Sync>>;
type OptionalConvResult = Result<Option<Theorem>, Box<dyn Error + Send + Sync>>;
mod tactics;
pub use tactics::{
    conj_tac, conv_tac, disch_tac, prove_imp_conj, prove_propositional, simp_tac, ConversionGoal,
    GoalRefinement,
};

/// Specialize and match an equality theorem's left side against the target.
///
/// This is the structural matching slice of HOL Light's REWR_CONV. Free
/// variables shared with hypotheses are fixed and instantiation must preserve
/// the hypotheses. The theorem's left side uses the target's exact spelling.
pub fn rewr_conv(universal: &UniversalRules, theorem: &Theorem, target: &Term) -> ConvResult {
    try_rewr_conv(universal, theorem, target)?
        .ok_or_else(|| "rewrite does not match the term".into())
}

/// Try a rewrite while distinguishing a miss from a malformed rewrite.
pub fn try_rewr_conv(
    universal: &UniversalRules,
    theorem: &Theorem,
    target: &Term,
) -> OptionalConvResult {
    let Some(result) = match_rewrite(universal, theorem, target, |theorem| {
        rewrite_left(theorem.conclusion())
    })?
    else {
        return Ok(None);
    };
    Ok(Some(align_conversion(result, target)?))
}

/// Match a conditional equation and apply it using a proof of its instantiated condition.
pub fn try_conditional_rewr_conv(
    core: &CoreTheory,
    theorem: &Theorem,
    target: &Term,
    prove: impl FnOnce(&Term) -> OptionalConvResult,
) -> OptionalConvResult {
    try_conditional_rewrite_where(core, theorem, target, prove, |_| Ok(true))
}

fn try_conditional_rewrite_where(
    core: &CoreTheory,
    theorem: &Theorem,
    target: &Term,
    prove: impl FnOnce(&Term) -> OptionalConvResult,
    accept: impl FnOnce(&Term) -> Result<bool, Box<dyn Error + Send + Sync>>,
) -> OptionalConvResult {
    let implication = core.implication_rules();
    let Some(matched) = match_rewrite(core.universal_rules(), theorem, target, |theorem| {
        let (_, equality) = implication.implication_sides(theorem)?;
        rewrite_left(equality)
    })?
    else {
        return Ok(None);
    };
    let (condition, equation) = implication.implication_sides(&matched)?;
    if !accept(equation)? {
        return Ok(None);
    }
    let Some(proof) = prove(condition)? else {
        return Ok(None);
    };
    if !proof.conclusion().alpha_eq(condition) {
        return Err("proof does not establish the rewrite condition".into());
    }
    Ok(Some(align_conversion(
        implication.mp(&matched, &proof)?,
        target,
    )?))
}

fn rewrite_left(equation: &Term) -> Result<&Term, Box<dyn Error + Send + Sync>> {
    equation
        .as_equality()
        .map(|(left, _)| left)
        .ok_or_else(|| "expected a rewrite equality".into())
}

fn match_rewrite(
    universal: &UniversalRules,
    theorem: &Theorem,
    target: &Term,
    left: impl FnOnce(&Theorem) -> Result<&Term, Box<dyn Error + Send + Sync>>,
) -> OptionalConvResult {
    let mut names: BTreeSet<_> = theorem
        .hypotheses()
        .iter()
        .chain([theorem.conclusion(), target])
        .flat_map(Term::free_variables)
        .map(|variable| variable.name)
        .collect();
    let mut fresh_names = (0..).map(|index| Name::global(format!("rewr_{index}")));
    let mut specialized = theorem.clone();
    while let Some((binder, _)) = universal.dest_forall(specialized.conclusion()) {
        let name = fresh_names
            .find(|name| names.insert(name.clone()))
            .expect("fresh variable names");
        let variable = Term::variable(Variable::new(name, binder.ty.clone()));
        specialized = universal.spec(variable, &specialized)?;
    }

    let fixed = specialized
        .hypotheses()
        .iter()
        .flat_map(Term::free_variables)
        .collect();
    let Ok(substitution) = term_match_with_fixed(left(&specialized)?, target, &fixed) else {
        return Ok(None);
    };
    let result = specialized.subst(&substitution)?;
    if result.hypotheses() != specialized.hypotheses() {
        return Ok(None);
    }

    Ok(Some(result))
}

/// Compose two successful conversions by transitivity, as in THENC.
pub fn then_conv(
    first: impl FnOnce(&Term) -> ConvResult,
    second: impl FnOnce(&Term) -> ConvResult,
    term: &Term,
) -> ConvResult {
    let first = align_conversion(first(term)?, term)?;
    let (_, middle) = first
        .conclusion()
        .as_equality()
        .ok_or("expected an equality")?;
    let second = align_conversion(second(middle)?, middle)?;
    Ok(rule::trans(&first, &second)?)
}

/// Try rewrite theorems in caller order, stopping at the first match.
pub fn first_rewrite(
    universal: &UniversalRules,
    theorems: &[Theorem],
    term: &Term,
) -> OptionalConvResult {
    for theorem in theorems {
        if let Some(proof) = try_rewr_conv(universal, theorem, term)? {
            return Ok(Some(proof));
        }
    }
    Ok(None)
}

/// Try equations and conditional equations in order, skipping unproved conditions.
pub fn first_contextual_rewrite(
    core: &CoreTheory,
    theorems: &[Theorem],
    term: &Term,
    mut prove: impl FnMut(&Term) -> OptionalConvResult,
) -> OptionalConvResult {
    for theorem in theorems {
        let result = try_contextual_rule(core, theorem, term, &mut prove, |_| Ok(true))?;
        if result.is_some() {
            return Ok(result);
        }
    }
    Ok(None)
}

fn try_contextual_rule(
    core: &CoreTheory,
    theorem: &Theorem,
    term: &Term,
    prove: impl FnOnce(&Term) -> OptionalConvResult,
    accept: impl FnOnce(&Term) -> Result<bool, Box<dyn Error + Send + Sync>>,
) -> OptionalConvResult {
    let universal = core.universal_rules();
    let (_, body) = universal.strip_forall(theorem.conclusion());
    if body.as_equality().is_some() {
        if let Some(proof) = try_rewr_conv(universal, theorem, term)? {
            if accept(proof.conclusion())? {
                return Ok(Some(proof));
            }
        }
        Ok(None)
    } else {
        try_conditional_rewrite_where(core, theorem, term, prove, accept)
    }
}

/// Index an ordered collection of rewrite theorems by the constant at
/// the head of each left side. Other patterns remain general candidates.
pub struct RewriteIndex<'a> {
    core: &'a CoreTheory,
    theorems: &'a [Theorem],
    constants: BTreeMap<Constant, Vec<usize>>,
    general: Vec<usize>,
    permutative: BTreeSet<usize>,
}

impl<'a> RewriteIndex<'a> {
    pub fn new(
        core: &'a CoreTheory,
        theorems: &'a [Theorem],
    ) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let mut index = Self {
            core,
            theorems,
            constants: BTreeMap::new(),
            general: Vec::new(),
            permutative: BTreeSet::new(),
        };
        let (implication, _) = core
            .implication_definition()
            .conclusion()
            .as_equality()
            .ok_or("expected an implication definition")?;
        for (position, theorem) in theorems.iter().enumerate() {
            let (bound, body) = core.universal_rules().strip_forall(theorem.conclusion());
            let equation = match body.as_binary_application() {
                Some((operator, _, consequent)) if operator == implication => consequent,
                _ => body,
            };
            let left = rewrite_left(equation)?;
            if is_permutative(theorem, &bound, equation) {
                index.permutative.insert(position);
            }
            match head_constant(left) {
                Some(constant) => index
                    .constants
                    .entry(constant.clone())
                    .or_default()
                    .push(position),
                None => index.general.push(position),
            }
        }
        Ok(index)
    }

    /// Try candidates in the original rule order using the usual proof checks.
    pub fn rewrite(
        &self,
        term: &Term,
        prove: impl FnMut(&Term) -> OptionalConvResult,
    ) -> OptionalConvResult {
        self.rewrite_where(term, prove, false)
    }

    fn rewrite_where(
        &self,
        term: &Term,
        mut prove: impl FnMut(&Term) -> OptionalConvResult,
        repeating: bool,
    ) -> OptionalConvResult {
        let mut candidates = self.general.clone();
        if let Some(positions) = head_constant(term).and_then(|head| self.constants.get(head)) {
            candidates.extend(positions);
            candidates.sort_unstable();
        }
        for position in candidates {
            let result = try_contextual_rule(
                self.core,
                &self.theorems[position],
                term,
                &mut prove,
                |equation| {
                    if !repeating {
                        return Ok(true);
                    }
                    accepts_repeated_rewrite(equation, self.permutative.contains(&position))
                },
            )?;
            if result.is_some() {
                return Ok(result);
            }
        }
        Ok(None)
    }

    /// Simplify bottom-up and prove conditions using truth, supplied facts,
    /// and recursive simplification. All attempts share the rewrite budget.
    pub fn simplify(
        &self,
        term: &Term,
        facts: &[Theorem],
        condition_depth: usize,
        mut steps: usize,
    ) -> ConvResult {
        let mut context = Vec::new();
        for fact in facts {
            extend_facts(self.core, &mut context, fact.clone())?;
        }
        self.simplify_with_budget(term, &context, condition_depth, &mut steps)
    }

    fn simplify_with_budget(
        &self,
        term: &Term,
        facts: &[Theorem],
        condition_depth: usize,
        steps: &mut usize,
    ) -> ConvResult {
        match self.simplify_term(term, facts, condition_depth, steps)? {
            Some(proof) => Ok(proof),
            None => Ok(Theorem::refl(term.clone())?),
        }
    }

    fn simplify_term(
        &self,
        term: &Term,
        facts: &[Theorem],
        condition_depth: usize,
        steps: &mut usize,
    ) -> OptionalConvResult {
        let children = if let Some((antecedent, consequent)) = implication_operands(self.core, term)
        {
            let left = self.simplify_term(antecedent, facts, condition_depth, steps)?;
            let rewritten = match &left {
                Some(proof) => rewrite_right(proof)?,
                None => antecedent,
            };
            let mut local_facts = facts.to_vec();
            extend_facts(
                self.core,
                &mut local_facts,
                Theorem::assume(rewritten.clone())?,
            )?;
            let right = self.simplify_term(consequent, &local_facts, condition_depth, steps)?;
            if left.is_some() || right.is_some() {
                Some(imp_conv(
                    self.core,
                    |term| left.map_or_else(|| Ok(Theorem::refl(term.clone())?), Ok),
                    |_, term| right.map_or_else(|| Ok(Theorem::refl(term.clone())?), Ok),
                    term,
                )?)
            } else {
                None
            }
        } else {
            convert_children(term, |child| {
                self.simplify_term(child, facts, condition_depth, steps)
            })?
        };
        repeat_at_root(
            &mut |target, steps| {
                let rewrite = self.rewrite_where(
                    target,
                    |condition| {
                        let Some(remaining) = condition_depth.checked_sub(1) else {
                            return Ok(None);
                        };
                        let truth = self.core.truth();
                        let find_fact = |term: &Term| {
                            std::iter::once(truth)
                                .chain(facts)
                                .find(|fact| fact.conclusion().alpha_eq(term))
                        };
                        if let Some(fact) = find_fact(condition) {
                            return Ok(Some(fact.clone()));
                        }
                        let proof =
                            self.simplify_with_budget(condition, facts, remaining, steps)?;
                        let Some(fact) = find_fact(rewrite_right(&proof)?) else {
                            return Ok(None);
                        };
                        Ok(Some(Theorem::eq_mp(&rule::sym(&proof)?, fact)?))
                    },
                    true,
                )?;
                if rewrite.is_some() {
                    return Ok(rewrite);
                }
                self.rewrite_from_facts(target, facts)
            },
            term,
            children,
            steps,
        )
    }

    fn rewrite_from_facts(&self, target: &Term, facts: &[Theorem]) -> OptionalConvResult {
        let truth = self.core.truth();
        for fact in facts {
            if let Some(proof) = rewrite_negated_fact(self.core, fact, target)? {
                return Ok(Some(proof));
            }
            let (bound, body) = self.core.universal_rules().strip_forall(fact.conclusion());
            if body.as_equality().is_some() {
                if let Some(proof) = try_rewr_conv(self.core.universal_rules(), fact, target)? {
                    if accepts_repeated_rewrite(
                        proof.conclusion(),
                        is_permutative(fact, &bound, body),
                    )? {
                        return Ok(Some(proof));
                    }
                }
            }
            if fact.conclusion().alpha_eq(target) && !truth.conclusion().alpha_eq(target) {
                let equality = Theorem::deduct_antisym(fact, truth)?;
                return Ok(Some(align_conversion(equality, target)?));
            }
        }
        Ok(None)
    }
}

fn is_permutative(theorem: &Theorem, bound: &[&Variable], equation: &Term) -> bool {
    let Some((left, right)) = equation.as_equality() else {
        return false;
    };
    let fixed = theorem
        .hypotheses()
        .iter()
        .flat_map(Term::free_variables)
        .filter(|variable| !bound.contains(&variable))
        .collect();
    term_match_with_fixed(left, right, &fixed).is_ok()
        && term_match_with_fixed(right, left, &fixed).is_ok()
}

fn accepts_repeated_rewrite(
    equation: &Term,
    permutative: bool,
) -> Result<bool, Box<dyn Error + Send + Sync>> {
    let (left, right) = equation
        .as_equality()
        .ok_or("expected a rewrite equality")?;
    Ok(if permutative {
        left.alpha_cmp(right).is_gt()
    } else {
        !left.alpha_eq(right)
    })
}

fn rewrite_negated_fact(core: &CoreTheory, fact: &Theorem, target: &Term) -> OptionalConvResult {
    let TermKind::Application(operator, proposition) = fact.conclusion().kind() else {
        return Ok(None);
    };
    let negation = core.negation_definition();
    if operator != rewrite_left(negation.conclusion())? {
        return Ok(None);
    }
    let falsity = core.falsity_definition();
    let false_term = rewrite_left(falsity.conclusion())?;
    if target.alpha_eq(false_term) {
        return Ok(None);
    }
    let premise = if proposition.alpha_eq(target) {
        Theorem::assume(target.clone())?
    } else if let Some((left, right)) = target.as_equality() {
        if !Term::equality(right.clone(), left.clone())?.alpha_eq(proposition) {
            return Ok(None);
        }
        rule::sym(&Theorem::assume(target.clone())?)?
    } else {
        return Ok(None);
    };
    let expanded = app_beta_rhs_rule(negation, proposition.clone())?;
    let implication = Theorem::eq_mp(&expanded, fact)?;
    let false_proof = core.implication_rules().mp(&implication, &premise)?;
    let all = Theorem::eq_mp(falsity, &Theorem::assume(false_term.clone())?)?;
    let target_proof = core.universal_rules().spec(target.clone(), &all)?;
    let mut equality = Theorem::deduct_antisym(&target_proof, &false_proof)?;
    for hypothesis in fact.hypotheses() {
        if !equality
            .hypotheses()
            .iter()
            .any(|existing| existing.alpha_eq(hypothesis))
        {
            equality = core
                .implication_rules()
                .add_asm(hypothesis.clone(), &equality)?;
        }
    }
    Ok(Some(align_conversion(equality, target)?))
}

fn extend_facts(
    core: &CoreTheory,
    facts: &mut Vec<Theorem>,
    fact: Theorem,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let (conjunction, _) = core
        .conjunction_definition()
        .conclusion()
        .as_equality()
        .ok_or("expected a conjunction definition")?;
    let rules = core.conjunction_rules();
    let mut pending = vec![fact];
    while let Some(fact) = pending.pop() {
        if let Some((operator, _, _)) = fact.conclusion().as_binary_application() {
            if operator == conjunction {
                pending.push(rules.conjunct2(&fact)?);
                pending.push(rules.conjunct1(&fact)?);
            }
        }
        facts.push(fact);
    }
    Ok(())
}

fn head_constant(mut term: &Term) -> Option<&Constant> {
    while let TermKind::Application(function, _) = term.kind() {
        term = function;
    }
    match term.kind() {
        TermKind::Constant(constant, _) => Some(constant),
        _ => None,
    }
}

/// Try the root first, descending on a miss. Both application children can
/// contribute a rewrite, as in HOL Light's ONCE_DEPTH_CONV.
pub fn once_depth_conv(convert: impl Fn(&Term) -> OptionalConvResult, term: &Term) -> ConvResult {
    match once_depth(&convert, term)? {
        Some(proof) => Ok(proof),
        None => Ok(Theorem::refl(term.clone())?),
    }
}

fn once_depth(convert: &impl Fn(&Term) -> OptionalConvResult, term: &Term) -> OptionalConvResult {
    if let Some(proof) = convert(term)? {
        return Ok(Some(align_conversion(proof, term)?));
    }
    convert_children(term, |child| once_depth(convert, child))
}

/// Rewrite children first, then repeat at the root of each visited term.
/// The budget counts successful rewrites across the traversal.
pub fn depth_conv(
    convert: impl Fn(&Term) -> OptionalConvResult,
    term: &Term,
    mut steps: usize,
) -> ConvResult {
    let proof = depth(&mut |term, _| convert(term), term, &mut steps)?;
    match proof {
        Some(proof) => Ok(proof),
        None => Ok(Theorem::refl(term.clone())?),
    }
}

fn depth(
    convert: &mut impl FnMut(&Term, &mut usize) -> OptionalConvResult,
    term: &Term,
    steps: &mut usize,
) -> OptionalConvResult {
    let proof = convert_children(term, |child| depth(convert, child, steps))?;
    repeat_at_root(convert, term, proof, steps)
}

fn repeat_at_root(
    convert: &mut impl FnMut(&Term, &mut usize) -> OptionalConvResult,
    term: &Term,
    mut proof: Option<Theorem>,
    steps: &mut usize,
) -> OptionalConvResult {
    loop {
        let current = match &proof {
            Some(theorem) => {
                theorem
                    .conclusion()
                    .as_equality()
                    .ok_or("expected an equality")?
                    .1
            }
            None => term,
        };
        let Some(next) = convert(current, steps)? else {
            return Ok(proof);
        };
        *steps = steps
            .checked_sub(1)
            .ok_or("rewrite step budget exhausted")?;
        let next = align_conversion(next, current)?;
        proof = Some(match proof {
            Some(previous) => rule::trans(&previous, &next)?,
            None => next,
        });
    }
}

fn convert_children(
    term: &Term,
    mut convert: impl FnMut(&Term) -> OptionalConvResult,
) -> OptionalConvResult {
    match term.kind() {
        TermKind::Application(function, argument) => {
            let left = convert(function)?;
            let right = convert(argument)?;
            match (left, right) {
                (Some(left), Some(right)) => Ok(Some(Theorem::app(&left, &right)?)),
                (Some(left), None) => Ok(Some(rule::rator(&left, argument.clone())?)),
                (None, Some(right)) => Ok(Some(rule::rand(function.clone(), &right)?)),
                (None, None) => Ok(None),
            }
        }
        TermKind::Abstraction(binder, body) => match convert(body)? {
            Some(proof) => Ok(Some(Theorem::abs(binder.clone(), &proof)?)),
            None => Ok(None),
        },
        _ => Ok(None),
    }
}

/// Apply a conversion to the function in an application.
pub fn rator_conv(convert: impl FnOnce(&Term) -> ConvResult, term: &Term) -> ConvResult {
    let TermKind::Application(function, argument) = term.kind() else {
        return Err("expected an application".into());
    };
    let proof = align_conversion(convert(function)?, function)?;
    Ok(rule::rator(&proof, argument.clone())?)
}

/// Apply a conversion to the argument in an application.
pub fn rand_conv(convert: impl FnOnce(&Term) -> ConvResult, term: &Term) -> ConvResult {
    let TermKind::Application(function, argument) = term.kind() else {
        return Err("expected an application".into());
    };
    let proof = align_conversion(convert(argument)?, argument)?;
    Ok(rule::rand(function.clone(), &proof)?)
}

/// Apply a conversion under a binder using kernel abstraction.
pub fn abs_conv(convert: impl FnOnce(&Term) -> ConvResult, term: &Term) -> ConvResult {
    let TermKind::Abstraction(binder, body) = term.kind() else {
        return Err("expected an abstraction".into());
    };
    let proof = align_conversion(convert(body)?, body)?;
    Ok(Theorem::abs(binder.clone(), &proof)?)
}

/// Rewrite an implication, making the rewritten antecedent available
/// as a local assumption while converting the consequent.
pub fn imp_conv(
    core: &CoreTheory,
    convert_antecedent: impl FnOnce(&Term) -> ConvResult,
    convert_consequent: impl FnOnce(&Theorem, &Term) -> ConvResult,
    term: &Term,
) -> ConvResult {
    let (antecedent, consequent) =
        implication_operands(core, term).ok_or("expected an implication")?;
    let (operator, _) = core
        .implication_definition()
        .conclusion()
        .as_equality()
        .ok_or("expected an implication definition")?;

    let left = align_conversion(convert_antecedent(antecedent)?, antecedent)?;
    let rewritten_antecedent = rewrite_right(&left)?;
    let local = Theorem::assume(rewritten_antecedent.clone())?;
    let right = align_conversion(convert_consequent(&local, consequent)?, consequent)?;
    let rewritten = Term::apply_many(
        operator.clone(),
        [rewritten_antecedent.clone(), rewrite_right(&right)?.clone()],
    )?;
    let rules = core.implication_rules();

    let original_antecedent = Theorem::eq_mp(&rule::sym(&left)?, &local)?;
    let original_consequent = rules.mp(&Theorem::assume(term.clone())?, &original_antecedent)?;
    let forward = rules.disch(
        rewritten_antecedent.clone(),
        &Theorem::eq_mp(&right, &original_consequent)?,
    )?;

    let new_antecedent = Theorem::eq_mp(&left, &Theorem::assume(antecedent.clone())?)?;
    let new_consequent = rules.mp(&Theorem::assume(rewritten)?, &new_antecedent)?;
    let reverse_equality = rule::prove_hyp(&new_antecedent, &rule::sym(&right)?)?;
    let reverse = rules.disch(
        antecedent.clone(),
        &Theorem::eq_mp(&reverse_equality, &new_consequent)?,
    )?;

    let mut result = Theorem::deduct_antisym(&reverse, &forward)?;
    let external = left.hypotheses().iter().chain(
        right
            .hypotheses()
            .iter()
            .filter(|hyp| !hyp.alpha_eq(rewritten_antecedent)),
    );
    for hypothesis in external {
        if !result
            .hypotheses()
            .iter()
            .any(|existing| existing.alpha_eq(hypothesis))
        {
            result = rules.add_asm(hypothesis.clone(), &result)?;
        }
    }
    Ok(result)
}

fn implication_operands<'a>(core: &CoreTheory, term: &'a Term) -> Option<(&'a Term, &'a Term)> {
    let (operator, antecedent, consequent) = term.as_binary_application()?;
    let (implication, _) = core.implication_definition().conclusion().as_equality()?;
    (operator == implication).then_some((antecedent, consequent))
}

fn rewrite_right(proof: &Theorem) -> Result<&Term, Box<dyn Error + Send + Sync>> {
    proof
        .conclusion()
        .as_equality()
        .map(|(_, right)| right)
        .ok_or_else(|| "expected a conversion equality".into())
}

fn align_conversion(proof: Theorem, term: &Term) -> ConvResult {
    let (left, _) = proof
        .conclusion()
        .as_equality()
        .ok_or("expected a conversion equality")?;
    if left == term {
        return Ok(proof);
    }
    Ok(rule::trans(
        &alpha_link_conv(left.clone(), term.clone())?,
        &proof,
    )?)
}

#[cfg(test)]
mod tests;
