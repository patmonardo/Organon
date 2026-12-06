//! Shared product syntax and proof rules over OpenTheory.
//!
//! Use HZ pair rules, HL pair.ml, and H4 pairSyntax and pairLib as
//! references for extending this one implementation.

use super::{equal::equation, RuleResult, UniversalRules};
use crate::ml::hol::{
    name::Name,
    object_thms::ObjectThms,
    rule,
    term::{Constant, Term, TermKind, Variable},
    term_subst::TermSubst,
    theorem::Theorem,
    type_subst::TypeSubst,
    types::{Type, TypeKind},
};
use crate::ml::hol::{term_match::term_match, types::TypeOp};

/// The pair constructor and projection laws exported by the pair-def article.
pub struct PairRules {
    product: TypeOp,
    pair: Constant,
    first: Projection,
    second: Projection,
}

impl PairRules {
    pub fn from_theorems(universal: &UniversalRules, imports: &ObjectThms) -> RuleResult<Self> {
        let pair = imported_constant(imports, ",")?;
        let product = imports
            .peek_type_op(&pair_name("*"))
            .ok_or("missing Data.Pair product type")?
            .data()
            .type_operator()?
            .clone();
        let first = Projection::load(universal, imports, &pair, &product, "fst", false)?;
        let second = Projection::load(universal, imports, &pair, &product, "snd", true)?;
        Ok(Self {
            product,
            pair,
            first,
            second,
        })
    }

    pub fn product_type(&self, left: Type, right: Type) -> Type {
        Type::operator(self.product.clone(), vec![left, right])
    }

    pub fn mk_pair(&self, left: Term, right: Term) -> RuleResult<Term> {
        let product = self.product_type(left.ty().clone(), right.ty().clone());
        let ty = Type::function(
            left.ty().clone(),
            Type::function(right.ty().clone(), product),
        );
        Ok(Term::apply_many(
            Term::constant(self.pair.clone(), ty),
            [left, right],
        )?)
    }

    pub fn dest_pair<'a>(&self, term: &'a Term) -> Option<(&'a Term, &'a Term)> {
        pair_operands(term, &self.pair, &self.product)
    }

    pub fn fst(&self, pair: Term) -> RuleResult<Term> {
        Term::apply(self.first.at_type(pair.ty())?, pair).map_err(Into::into)
    }

    pub fn snd(&self, pair: Term) -> RuleResult<Term> {
        Term::apply(self.second.at_type(pair.ty())?, pair).map_err(Into::into)
    }

    pub fn fst_pair(&self, pair: &Term) -> RuleResult<Theorem> {
        self.first.reduce(pair)
    }

    pub fn snd_pair(&self, pair: &Term) -> RuleResult<Theorem> {
        self.second.reduce(pair)
    }

    pub fn projection_equations(&self) -> [&Theorem; 2] {
        [&self.first.quantified_law, &self.second.quantified_law]
    }

    /// Follow both projection paths in a pair pattern, recording the
    /// replacement for each variable and its reduction on the pattern.
    pub(super) fn lower_pattern(
        &self,
        pattern: &Term,
        replacement: Term,
        reduction: &Theorem,
        bindings: &mut Vec<PairBinding>,
    ) -> RuleResult<()> {
        if let TermKind::Variable(variable) = pattern.kind() {
            bindings.push(PairBinding {
                variable: variable.clone(),
                replacement,
                reduction: rule::sym(reduction)?,
            });
            return Ok(());
        }

        let (left, right) = self
            .dest_pair(pattern)
            .ok_or("function arguments must be variables or pairs of variable patterns")?;
        for (projection, child) in [(&self.first, left), (&self.second, right)] {
            let operator = projection.at_type(pattern.ty())?;
            let projected = Term::apply(operator.clone(), replacement.clone())?;
            let transport = rule::rand(operator, reduction)?;
            let child_reduction = rule::trans(&transport, &projection.reduce(pattern)?)?;
            self.lower_pattern(child, projected, &child_reduction, bindings)?;
        }
        Ok(())
    }
}

pub(super) struct PairBinding {
    pub variable: Variable,
    pub replacement: Term,
    /// Equality from the original variable to the projection of the pattern.
    pub reduction: Theorem,
}

struct Projection {
    operator: Term,
    law: Theorem,
    quantified_law: Theorem,
}

impl Projection {
    fn load(
        universal: &UniversalRules,
        imports: &ObjectThms,
        pair: &Constant,
        product: &TypeOp,
        name: &str,
        second: bool,
    ) -> RuleResult<Self> {
        let constant = imported_constant(imports, name)?;
        for (_, proof) in imports.proofs() {
            let theorem = proof.data().theorem()?;
            let (variables, body) = universal.strip_forall(theorem.conclusion());
            let [a, b] = variables.as_slice() else {
                continue;
            };
            let (TypeKind::Variable(a_type), TypeKind::Variable(b_type)) =
                (a.ty.kind(), b.ty.kind())
            else {
                continue;
            };
            if !theorem.hypotheses().is_empty() || a_type == b_type {
                continue;
            }
            let Some((left, right)) = body.as_equality() else {
                continue;
            };
            let TermKind::Application(operator, operand) = left.kind() else {
                continue;
            };
            let Some((first, last)) = pair_operands(operand, pair, product) else {
                continue;
            };
            let selected = if second { last } else { first };
            if matches!(operator.kind(), TermKind::Constant(actual, _) if actual == &constant)
                && matches!(first.kind(), TermKind::Variable(variable) if variable == *a)
                && matches!(last.kind(), TermKind::Variable(variable) if variable == *b)
                && right == selected
            {
                let law = universal.spec(first.clone(), theorem)?;
                let law = universal.spec(last.clone(), &law)?;
                return Ok(Self {
                    operator: operator.clone(),
                    law,
                    quantified_law: theorem.clone(),
                });
            }
        }
        Err(format!("missing projection theorem for Data.Pair.{name}").into())
    }

    fn at_type(&self, product: &Type) -> RuleResult<Term> {
        let (domain, _) = self
            .operator
            .ty()
            .as_function()
            .ok_or("expected a projection function")?;
        let types = TypeSubst::match_type(domain, product)?;
        let substitution = TermSubst::new(types, [])?;
        Ok(substitution
            .apply(&self.operator)?
            .unwrap_or_else(|| self.operator.clone()))
    }

    fn reduce(&self, pair: &Term) -> RuleResult<Theorem> {
        let applied = Term::apply(self.at_type(pair.ty())?, pair.clone())?;
        let (pattern, _) = equation(&self.law)?;
        Ok(self.law.subst(&term_match(pattern, &applied)?)?)
    }
}

fn pair_operands<'a>(
    term: &'a Term,
    pair: &Constant,
    product: &TypeOp,
) -> Option<(&'a Term, &'a Term)> {
    let (operator, left, right) = term.as_binary_application()?;
    let TypeKind::Operator(actual_product, types) = term.ty().kind() else {
        return None;
    };
    let [first, second] = types.as_slice() else {
        return None;
    };
    (matches!(operator.kind(), TermKind::Constant(actual, _) if actual == pair)
        && actual_product == product
        && first == left.ty()
        && second == right.ty())
    .then_some((left, right))
}

fn pair_name(component: &str) -> Name {
    Name::new(vec!["Data".into(), "Pair".into()], component)
}

fn imported_constant(imports: &ObjectThms, component: &str) -> RuleResult<Constant> {
    let name = pair_name(component);
    Ok(imports
        .peek_const(&name)
        .ok_or_else(|| format!("missing {name}"))?
        .data()
        .constant()?
        .clone())
}
