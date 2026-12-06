//! Proof-producing reductions for Boolean and option case operators.

use super::{conversion::rewrite_right, rewr_conv, try_rewr_conv};
use crate::ml::hol::{
    hol_0::{boolean, CoreTheory, OptionDatatype, RuleResult},
    name::Name,
    object_thms::ObjectThms,
    rule,
    term::{Constant, Term, TermKind},
    theorem::Theorem,
    types::{Type, TypeKind},
};

/// The polymorphic OpenTheory conditional and its two computation laws.
pub struct ConditionalRules {
    operator: Constant,
    when_true: Theorem,
    when_false: Theorem,
}

impl ConditionalRules {
    pub fn from_theorems(core: &CoreTheory, imports: &ObjectThms) -> RuleResult<Self> {
        let name = Name::new(vec!["Data".into(), "Bool".into()], "cond");
        let operator = imports
            .peek_const(&name)
            .ok_or("missing Boolean conditional")?
            .data()
            .constant()?
            .clone();
        let law = |condition: bool| -> RuleResult<Theorem> {
            let boolean = boolean(core, condition)?;
            for (_, proof) in imports.proofs() {
                let theorem = proof.data().theorem()?;
                let (variables, body) = core.universal_rules().strip_forall(theorem.conclusion());
                let [a, b] = variables.as_slice() else {
                    continue;
                };
                let Some((left, right)) = body.as_equality() else {
                    continue;
                };
                let (head, arguments) = left.strip_applications();
                if theorem.hypotheses().is_empty()
                    && matches!(head.kind(), TermKind::Constant(actual, _) if actual == &operator)
                    && matches!(a.ty.kind(), TypeKind::Variable(_))
                    && arguments
                        == [
                            &boolean,
                            &Term::variable((*a).clone()),
                            &Term::variable((*b).clone()),
                        ]
                    && right
                        == &Term::variable(if condition {
                            (*a).clone()
                        } else {
                            (*b).clone()
                        })
                {
                    return Ok(theorem.clone());
                }
            }
            Err("missing Boolean conditional computation law".into())
        };
        let when_true = law(true)?;
        let when_false = law(false)?;
        Ok(Self {
            operator,
            when_true,
            when_false,
        })
    }

    pub fn term(&self, condition: Term, yes: Term, no: Term) -> RuleResult<Term> {
        let ty = yes.ty().clone();
        let operator_type = Type::function(
            Type::bool(),
            Type::function(ty.clone(), Type::function(ty.clone(), ty)),
        );
        Ok(Term::apply_many(
            Term::constant(self.operator.clone(), operator_type),
            [condition, yes, no],
        )?)
    }

    pub fn computation_laws(&self) -> [Theorem; 2] {
        [self.when_true.clone(), self.when_false.clone()]
    }

    pub fn reduce(&self, core: &CoreTheory, term: &Term, guard: &Theorem) -> RuleResult<Theorem> {
        let (operator, arguments) = term.strip_applications();
        let [input_condition, yes, no] = arguments.as_slice() else {
            return Err("expected a conditional".into());
        };
        let (condition, value) = guard
            .conclusion()
            .as_equality()
            .ok_or("expected a guard equation")?;
        let law = if value == &boolean(core, true)? {
            &self.when_true
        } else if value == &boolean(core, false)? {
            &self.when_false
        } else {
            return Err("expected a Boolean guard decision".into());
        };
        if !input_condition.alpha_eq(condition) {
            return Err("guard proof does not match residual conditional".into());
        }
        let lifted = rule::rator(
            &rule::rator(&rule::rand(operator.clone(), guard)?, (*yes).clone())?,
            (*no).clone(),
        )?;
        let rewritten = rewrite_right(&lifted)?;
        let proof = rewr_conv(core.universal_rules(), law, rewritten)?;
        Ok(rule::trans(&lifted, &proof)?)
    }
}

impl OptionDatatype {
    /// Reduce an option case whose input exposes a constructor, returning an
    /// equality theorem. Apply the selected SOME branch's outer beta step if
    /// it is a lambda. A symbolic scrutinee leaves the conversion inapplicable.
    pub fn case_conv(&self, core: &CoreTheory, term: &Term) -> RuleResult<Option<Theorem>> {
        let [none, some] = self.case_equations();
        if let Some(theorem) = try_rewr_conv(core.universal_rules(), none, term)? {
            return Ok(Some(theorem));
        }
        let Some(theorem) = try_rewr_conv(core.universal_rules(), some, term)? else {
            return Ok(None);
        };
        let (_, result) = theorem
            .conclusion()
            .as_equality()
            .ok_or("expected a case equality")?;
        if let TermKind::Application(operator, _) = result.kind() {
            if matches!(operator.kind(), TermKind::Abstraction(..)) {
                return Ok(Some(rule::trans(
                    &theorem,
                    &Theorem::beta_conv(result.clone())?,
                )?));
            }
        }
        Ok(Some(theorem))
    }
}
