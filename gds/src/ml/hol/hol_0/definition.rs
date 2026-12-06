//! Function definition and constant specification over checked existential witnesses.

use super::{
    bool::CoreTheory,
    equal::{app_beta_rhs_rule, equation, equation_term, list_app_beta_rhs_rule, subst_conv},
    pair::PairRules,
    RuleResult,
};
use crate::ml::hol::{
    command::Command,
    name::Name,
    object::Provenance,
    object_data::ObjectData,
    object_read::ReadArticle,
    object_thms::ObjectThms,
    rule,
    term::{Constant, ConstantProvenance, Term, TermKind, Variable},
    term_subst::TermSubst,
    theorem::Theorem,
    type_subst::TypeSubst,
    types::Type,
};
use std::collections::BTreeSet;

impl CoreTheory {
    /// Recover the defining theorem from the constant's recorded defineConst.
    pub fn injective_definition(function_def: &ReadArticle) -> RuleResult<Theorem> {
        function_definition(function_def, "injective")
    }

    /// Define a fresh function from an optionally quantified equation with
    /// distinct variables or nested pair patterns. Include the pair-def
    /// exports in the symbol context when using pair patterns.
    pub fn new_fun_definition(
        &self,
        input: &Term,
        imports: &ObjectThms,
    ) -> RuleResult<FunctionDefinition> {
        let (quantified, body) = self.universal_rules().strip_forall(input);
        let (left, right) = equation_term(body)?;
        let (head, arguments) = left.strip_applications();
        let TermKind::Variable(function) = head.kind() else {
            return Err("the left side must have a fresh function variable at its head".into());
        };
        if imports.peek_const(&function.name).is_some() {
            return Err(format!("constant {} is already in scope", function.name).into());
        }

        let pairs = arguments
            .iter()
            .any(|argument| !matches!(argument.kind(), TermKind::Variable(_)))
            .then(|| PairRules::from_theorems(self.universal_rules(), imports))
            .transpose()?;
        let used_names: BTreeSet<_> = left
            .free_variables()
            .into_iter()
            .chain(right.free_variables())
            .map(|variable| variable.name)
            .collect();
        let mut fresh_names = (0..)
            .map(|index| Name::global(format!("hol0_arg{index}")))
            .filter(|name| !used_names.contains(name));

        let mut parameters = Vec::new();
        let mut abstraction_variables = Vec::with_capacity(arguments.len());
        let mut pair_bindings = Vec::new();
        for argument in &arguments {
            if let TermKind::Variable(parameter) = argument.kind() {
                parameters.push(parameter.clone());
                abstraction_variables.push(parameter.clone());
            } else {
                let pairs = pairs
                    .as_ref()
                    .ok_or("missing pair theory for function pattern")?;
                let name = fresh_names
                    .next()
                    .expect("only finitely many names are in use");
                let variable = Variable::new(name, argument.ty().clone());
                let first = pair_bindings.len();
                pairs.lower_pattern(
                    argument,
                    Term::variable(variable.clone()),
                    &Theorem::refl((*argument).clone())?,
                    &mut pair_bindings,
                )?;
                parameters.extend(
                    pair_bindings[first..]
                        .iter()
                        .map(|binding| binding.variable.clone()),
                );
                abstraction_variables.push(variable);
            }
        }
        let mut seen = BTreeSet::new();
        for parameter in &parameters {
            if !seen.insert(parameter) {
                return Err(format!("repeated function parameter {}", parameter.name).into());
            }
        }

        let substitution = TermSubst::monomorphic(
            pair_bindings
                .iter()
                .map(|binding| (binding.variable.clone(), binding.replacement.clone())),
        )?;
        let lowered = substitution.apply(right)?.unwrap_or_else(|| right.clone());
        let abstraction = Term::abstract_many(abstraction_variables.into_iter(), lowered);
        let (constant, definition) = Theorem::define_const(function.name.clone(), abstraction)?;
        let applied = list_app_beta_rhs_rule(&definition, arguments.into_iter().cloned())?;
        let applied = if pair_bindings.is_empty() {
            applied
        } else {
            // Fill exactly the original parameter positions with the
            // projections proven by the pair article, then reverse the result.
            let reductions: Vec<_> = pair_bindings
                .into_iter()
                .map(|binding| (binding.variable, binding.reduction))
                .collect();
            let projected = subst_conv(&reductions, right.clone(), right)?;
            rule::trans(&applied, &rule::sym(&projected)?)?
        };

        // HZ puts previously unquantified parameters outermost, then keeps
        // the input's quantifier order for the remaining parameters.
        let implicit = parameters
            .iter()
            .filter(|parameter| !quantified.contains(parameter));
        let explicit = quantified
            .iter()
            .copied()
            .filter(|parameter| seen.contains(parameter));
        let equation = implicit
            .chain(explicit)
            .rev()
            .try_fold(applied, |theorem, variable| {
                self.universal_rules().gen(variable.clone(), &theorem)
            })?;
        Ok(FunctionDefinition {
            constant,
            definition,
            equation,
        })
    }
}

/// A defined constant, its lambda definition, and its quantified application law.
pub struct FunctionDefinition {
    pub constant: Constant,
    pub definition: Theorem,
    pub equation: Theorem,
}

/// Recover the counterpart of HZ's ONTO definition from function-def.
pub fn surjective_definition(function_def: &ReadArticle) -> RuleResult<Theorem> {
    function_definition(function_def, "surjective")
}

fn function_definition(article: &ReadArticle, component: &str) -> RuleResult<Theorem> {
    let name = Name::new(vec!["Function".into()], component);
    let symbols = ObjectThms::from_exports(article.exports.values())?;
    let constant = symbols
        .peek_const(&name)
        .ok_or_else(|| format!("missing {name}"))?;
    if let Provenance::Special {
        command: Command::DefineConst,
        generated,
        ..
    } = constant.provenance()
    {
        // The article exports the pointwise equation. Its symbol retains
        // the original constant and defining equation as sibling results.
        if let [ObjectData::Const(_), ObjectData::Thm(definition)] = generated.as_ref() {
            return Ok(definition.clone());
        }
    }
    Err(format!("missing {name} defining inference").into())
}

/// A HOL Zero-style constant specification context over imported OpenTheory proofs.
pub struct ConstantSpecification {
    choice: Theorem,
    occupied: BTreeSet<Name>,
}

impl ConstantSpecification {
    /// Load the bool-class theorem equating existential quantification with selection.
    pub fn from_theorems(imports: &ObjectThms) -> RuleResult<Self> {
        let choice = imports
            .proofs()
            .filter_map(|(_, proof)| proof.data().theorem().ok())
            .find(|theorem| is_exists_choice(theorem))
            .cloned()
            .ok_or("missing bool-class existential choice theorem")?;
        Ok(Self {
            choice,
            occupied: imports.constant_names().cloned().collect(),
        })
    }

    /// Specify one fresh constant per named leading existential binder.
    ///
    /// Include the existing theory's symbols in the imports. Successful calls
    /// reserve the new names in this context.
    pub fn new_const_specification(
        &mut self,
        names: &[Name],
        existence: &Theorem,
    ) -> RuleResult<(Vec<Constant>, Theorem)> {
        if names.is_empty() {
            return Err("constant specification requires at least one name".into());
        }
        if !existence.hypotheses().is_empty() || !existence.conclusion().free_variables().is_empty()
        {
            return Err(
                "constant specification requires a closed theorem without hypotheses".into(),
            );
        }

        let referenced: BTreeSet<_> = ObjectThms::theorem_constant_names(existence).collect();
        let mut fresh = BTreeSet::new();
        for name in names {
            if self.occupied.contains(name) || referenced.contains(name) || !fresh.insert(name) {
                return Err(format!("constant name {name} is already used").into());
            }
        }

        let mut body = existence.conclusion();
        let mut type_variables = None;
        for _ in names {
            let (_, binder, rest) = self.exists_predicate(body)?;
            let variables = binder.ty.variables();
            if type_variables
                .as_ref()
                .is_some_and(|previous| previous != &variables)
            {
                return Err(
                    "specified existential variables must have the same type variables".into(),
                );
            }
            type_variables = Some(variables);
            body = rest;
        }
        if !body
            .type_variables()
            .is_subset(&type_variables.expect("nonempty name list"))
        {
            return Err(
                "existential body has type variables absent from the specified variables".into(),
            );
        }

        let mut result = existence.clone();
        let mut constants = Vec::with_capacity(names.len());
        for name in names {
            let (predicate, _, _) = self.exists_predicate(result.conclusion())?;
            let selected = self.select_witness(&result)?;
            let TermKind::Application(_, witness) = selected.conclusion().kind() else {
                return Err("expected the predicate applied to its chosen witness".into());
            };
            let (constant, definition) = Theorem::define_const(name.clone(), witness.clone())?;
            let replaced = rule::rand(predicate.clone(), &rule::sym(&definition)?)?;
            let assertion = Theorem::eq_mp(&replaced, &selected)?;
            result = Theorem::eq_mp(
                &Theorem::beta_conv(assertion.conclusion().clone())?,
                &assertion,
            )?;
            constants.push(constant);
        }

        self.occupied
            .extend(referenced.into_iter().chain(fresh).cloned());
        Ok((constants, result))
    }

    /// Replace an existential quantifier with its predicate applied to the selected witness.
    pub(super) fn select_witness(&self, existence: &Theorem) -> RuleResult<Theorem> {
        let (predicate, _, _) = self.exists_predicate(existence.conclusion())?;
        let (operator, _) = equation(&self.choice)?;
        let types = TypeSubst::match_type(
            operator.ty(),
            &Type::function(predicate.ty().clone(), Type::bool()),
        )?;
        let choice = self.choice.subst(&TermSubst::new(types, [])?)?;
        let expanded = app_beta_rhs_rule(&choice, predicate.clone())?;
        Ok(Theorem::eq_mp(&expanded, existence)?)
    }

    fn exists_predicate<'a>(
        &self,
        term: &'a Term,
    ) -> RuleResult<(&'a Term, &'a Variable, &'a Term)> {
        let (operator, _) = equation(&self.choice)?;
        if let TermKind::Application(head, predicate) = term.kind() {
            match (head.kind(), operator.kind(), predicate.kind()) {
                (
                    TermKind::Constant(actual, _),
                    TermKind::Constant(expected, _),
                    TermKind::Abstraction(binder, body),
                ) if actual == expected => return Ok((predicate, binder, body)),
                _ => {}
            }
        }
        Err("expected a leading existential binder".into())
    }
}

fn is_exists_choice(theorem: &Theorem) -> bool {
    let Ok((left, right)) = equation(theorem) else {
        return false;
    };
    let TermKind::Abstraction(predicate, body) = right.kind() else {
        return false;
    };
    let TermKind::Application(function, operand) = body.kind() else {
        return false;
    };
    let TermKind::Application(select, argument) = operand.kind() else {
        return false;
    };
    theorem.hypotheses().is_empty()
        && matches!(left.kind(), TermKind::Constant(c, _)
            if c.name().namespace() == ["Data", "Bool"] && c.name().component() == "?")
        && matches!(function.kind(), TermKind::Variable(v) if v == predicate)
        && matches!(argument.kind(), TermKind::Variable(v) if v == predicate)
        && matches!(select.kind(), TermKind::Constant(c, _)
            if c.name() == &Name::global("select") && c.provenance() == &ConstantProvenance::Undefined)
}
