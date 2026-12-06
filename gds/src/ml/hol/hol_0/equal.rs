//! Proof-producing alpha, beta, eta, and equality substitution.

use super::{bool::CoreTheory, RuleResult};
use crate::ml::hol::{
    name::Name,
    object_read::ReadArticle,
    rule,
    term::{Term, TermKind, Variable},
    term_subst::TermSubst,
    theorem::Theorem,
    type_subst::TypeSubst,
    types::{Type, TypeKind},
};
use std::collections::BTreeSet;

impl CoreTheory {
    /// Prove `(λx. f x) = f` using the eta theorem from axiom-extensionality.
    pub fn eta_conv(&self, extensionality: &ReadArticle, term: &Term) -> RuleResult<Theorem> {
        let function = eta_function(term).ok_or(
            "expected a lambda applying a function to its binder, with the binder absent from the function's free variables",
        )?;
        let (eta, generic_type) = extensionality
            .exports
            .values()
            .find_map(|export| {
                let theorem = &export.theorem;
                self.eta_function_type(theorem).map(|ty| (theorem, ty))
            })
            .ok_or("missing the polymorphic eta theorem from axiom-extensionality")?;
        let types = TypeSubst::match_type(generic_type, function.ty())?;
        let instantiated = eta.subst(&TermSubst::new(types, [])?)?;
        let specialized = self
            .universal_rules()
            .spec(function.clone(), &instantiated)?;
        // Keep the input's exact binder spelling in the resulting equation.
        Ok(rule::trans(&Theorem::refl(term.clone())?, &specialized)?)
    }

    fn eta_function_type<'a>(&self, theorem: &'a Theorem) -> Option<&'a Type> {
        if !theorem.hypotheses().is_empty() {
            return None;
        }
        let (variable, equality) = self.universal_rules().dest_forall(theorem.conclusion())?;
        let (domain, range) = variable.ty.as_function()?;
        let (TypeKind::Variable(domain), TypeKind::Variable(range)) = (domain.kind(), range.kind())
        else {
            return None;
        };
        let (left, right) = equality.as_equality()?;
        (domain != range
            && matches!(right.kind(), TermKind::Variable(function) if function == variable)
            && eta_function(left) == Some(right))
        .then_some(&variable.ty)
    }
}

fn eta_function(term: &Term) -> Option<&Term> {
    let TermKind::Abstraction(variable, body) = term.kind() else {
        return None;
    };
    let TermKind::Application(function, argument) = body.kind() else {
        return None;
    };
    match argument.kind() {
        TermKind::Variable(argument)
            if argument == variable && !function.free_variables().contains(variable) =>
        {
            Some(function)
        }
        _ => None,
    }
}

/// Chain a nonempty list of equalities in order.
pub fn list_eq_trans_rule(equalities: &[Theorem]) -> RuleResult<Theorem> {
    let (first, rest) = equalities
        .split_first()
        .ok_or("expected at least one equality theorem")?;
    rest.iter()
        .try_fold(first.clone(), |proof, next| Ok(rule::trans(&proof, next)?))
}

/// Prove that the input term equals the supplied alpha-equivalent spelling.
pub fn alpha_link_conv(target: Term, input: Term) -> RuleResult<Theorem> {
    Ok(rule::trans(
        &Theorem::refl(input)?,
        &Theorem::refl(target)?,
    )?)
}

/// Rename the outermost binder of a lambda, avoiding capture.
pub fn alpha_conv(replacement: Variable, input: Term) -> RuleResult<Theorem> {
    let TermKind::Abstraction(variable, body) = input.kind() else {
        return Err("expected a lambda abstraction".into());
    };
    if replacement.ty != variable.ty {
        return Err("replacement and original binder must have the same type".into());
    }
    if input.free_variables().contains(&replacement) {
        return Err("the replacement binder occurs free in the input".into());
    }
    let substitution =
        TermSubst::monomorphic([(variable.clone(), Term::variable(replacement.clone()))])?;
    let renamed_body = substitution.apply(body)?.unwrap_or_else(|| body.clone());
    alpha_link_conv(Term::abstract_over(replacement, renamed_body), input)
}

/// Apply the same argument to both sides, then beta-reduce the right side.
pub fn app_beta_rhs_rule(theorem: &Theorem, operand: Term) -> RuleResult<Theorem> {
    let applied = rule::rator(theorem, operand)?;
    let (_, right) = equation(&applied)?;
    Ok(rule::trans(&applied, &Theorem::beta_conv(right.clone())?)?)
}

/// Repeatedly apply arguments, beta-reducing each right-hand application.
pub fn list_app_beta_rhs_rule(
    theorem: &Theorem,
    operands: impl IntoIterator<Item = Term>,
) -> RuleResult<Theorem> {
    operands
        .into_iter()
        .try_fold(theorem.clone(), |proof, operand| {
            app_beta_rhs_rule(&proof, operand)
        })
}

/// Apply the same argument to both sides and beta-reduce both applications.
pub fn app_beta_rule(theorem: &Theorem, operand: Term) -> RuleResult<Theorem> {
    beta_apply(theorem, &Theorem::refl(operand)?)
}

/// Repeatedly apply arguments, beta-reducing both sides at each step.
pub fn list_app_beta_rule(
    theorem: &Theorem,
    operands: impl IntoIterator<Item = Term>,
) -> RuleResult<Theorem> {
    operands
        .into_iter()
        .try_fold(theorem.clone(), |proof, operand| {
            app_beta_rule(&proof, operand)
        })
}

/// Rewrite free subterms in one parallel pass using proved equalities.
///
/// An outer match takes precedence over its subterms. For alpha-equivalent
/// left sides the first equality wins. All supplied proofs contribute their
/// hypotheses and axiom dependencies, including proofs that do not match.
pub fn subs_conv(equalities: &[Theorem], term: Term) -> RuleResult<Theorem> {
    if equalities.is_empty() {
        return Ok(Theorem::refl(term)?);
    }

    // The placeholders must survive under the input's binders and stay
    // distinct from free variables introduced by the equality proofs.
    let mut used_names = term_variable_names(&term);

    let sides = equalities
        .iter()
        .map(equation)
        .collect::<RuleResult<Vec<_>>>()?;
    for (left, right) in &sides {
        used_names.extend(
            left.free_variables()
                .into_iter()
                .chain(right.free_variables())
                .map(|v| v.name),
        );
    }
    let fresh_names = (0..)
        .map(|index| Name::global(format!("subs{index}")))
        .filter(|name| !used_names.contains(name));
    let sites: Vec<_> = sides
        .into_iter()
        .zip(fresh_names)
        .map(|((pattern, _), name)| SubstitutionSite {
            pattern,
            free: pattern.free_variables(),
            placeholder: Variable::new(name, pattern.ty().clone()),
        })
        .collect();

    // Abstract over the matched positions, then apply each equality proof.
    // Beta conversion fills the two sides without capturing free variables.
    let body = substitution_body(&term, &sites, &mut Vec::new())?;
    let function = Term::abstract_many(sites.into_iter().map(|site| site.placeholder), body);
    let rewritten = apply_template_equalities(function, equalities)?;
    // A matched subterm can have different binder names from the proof's left side.
    Ok(rule::trans(&Theorem::refl(term)?, &rewritten)?)
}

/// Rewrite the free occurrences marked by the template variables.
///
/// Instantiating the template with the left sides must reproduce the input up
/// to alpha-equivalence. With repeated variables, the last binding is
/// innermost and selects the replacement, as in HZ's implementation. All
/// equality theorems contribute their hypotheses and axiom dependencies.
pub fn subst_conv(
    bindings: &[(Variable, Theorem)],
    template: Term,
    input: &Term,
) -> RuleResult<Theorem> {
    let function = Term::abstract_many(
        bindings.iter().map(|(variable, _)| variable.clone()),
        template,
    );
    let equality =
        apply_template_equalities(function, bindings.iter().map(|(_, theorem)| theorem))?;
    let (left, _) = equation(&equality)?;
    if !left.alpha_eq(input) {
        return Err(
            "the template instantiated with the left sides of the equalities must match the input"
                .into(),
        );
    }
    Ok(equality)
}

/// Apply a proof-producing conversion to a theorem's conclusion.
pub fn conv_rule(
    conversion: impl FnOnce(&Term) -> RuleResult<Theorem>,
    theorem: &Theorem,
) -> RuleResult<Theorem> {
    let equality = conversion(theorem.conclusion())?;
    Ok(Theorem::eq_mp(&equality, theorem)?)
}

/// Rewrite a theorem's conclusion in one pass using proved equalities.
pub fn subs_rule(equalities: &[Theorem], theorem: &Theorem) -> RuleResult<Theorem> {
    conv_rule(|term| subs_conv(equalities, term.clone()), theorem)
}

/// Rewrite a theorem's conclusion at the positions selected by a template.
pub fn subst_rule(
    bindings: &[(Variable, Theorem)],
    template: Term,
    theorem: &Theorem,
) -> RuleResult<Theorem> {
    conv_rule(|term| subst_conv(bindings, template, term), theorem)
}

pub(super) struct SubstitutionSite<'a> {
    pub(super) pattern: &'a Term,
    pub(super) free: BTreeSet<Variable>,
    pub(super) placeholder: Variable,
}

pub(super) fn term_variable_names(term: &Term) -> BTreeSet<Name> {
    let mut names = BTreeSet::new();
    let mut pending = vec![term];
    while let Some(subterm) = pending.pop() {
        match subterm.kind() {
            TermKind::Constant(..) => {}
            TermKind::Variable(variable) => {
                names.insert(variable.name.clone());
            }
            TermKind::Application(function, argument) => pending.extend([function, argument]),
            TermKind::Abstraction(variable, body) => {
                names.insert(variable.name.clone());
                pending.push(body);
            }
        }
    }
    names
}

pub(super) fn substitution_body<'a>(
    term: &'a Term,
    sites: &[SubstitutionSite<'_>],
    binders: &mut Vec<&'a Variable>,
) -> RuleResult<Term> {
    if let Some(site) = sites.iter().find(|site| {
        site.pattern.alpha_eq(term) && !binders.iter().any(|binder| site.free.contains(binder))
    }) {
        return Ok(Term::variable(site.placeholder.clone()));
    }

    Ok(match term.kind() {
        TermKind::Application(function, argument) => Term::apply(
            substitution_body(function, sites, binders)?,
            substitution_body(argument, sites, binders)?,
        )?,
        TermKind::Abstraction(variable, body) => {
            binders.push(variable);
            let body = substitution_body(body, sites, binders)?;
            binders.pop();
            Term::abstract_over(variable.clone(), body)
        }
        _ => term.clone(),
    })
}

pub(super) fn beta_apply(functions: &Theorem, arguments: &Theorem) -> RuleResult<Theorem> {
    let applications = Theorem::app(functions, arguments)?;
    let (left, right) = equation(&applications)?;
    let left_beta = Theorem::beta_conv(left.clone())?;
    let right_beta = Theorem::beta_conv(right.clone())?;
    Ok(rule::trans(
        &rule::trans(&rule::sym(&left_beta)?, &applications)?,
        &right_beta,
    )?)
}

fn apply_template_equalities<'a>(
    function: Term,
    equalities: impl IntoIterator<Item = &'a Theorem>,
) -> RuleResult<Theorem> {
    equalities
        .into_iter()
        .try_fold(Theorem::refl(function)?, |proof, equality| {
            beta_apply(&proof, equality)
        })
}

pub(super) fn equation_term(term: &Term) -> RuleResult<(&Term, &Term)> {
    term.as_equality().ok_or_else(|| "expected equality".into())
}

pub(super) fn equation(theorem: &Theorem) -> RuleResult<(&Term, &Term)> {
    equation_term(theorem.conclusion())
}
