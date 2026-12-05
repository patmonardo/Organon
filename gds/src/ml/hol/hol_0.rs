//! HOL Zero-style forward rules derived in the OpenTheory kernel.

mod natural;
mod natural_eval;
mod natural_laws;
mod pair;
mod recursion;
pub use natural::{NaturalNumbers, NaturalNumerals, NaturalOp, NaturalOperations};
pub use natural_eval::NaturalEvaluation;
pub use natural_laws::NaturalLaws;
pub use pair::PairRules;
pub use recursion::RecursiveFunctionDefinition;

use std::{collections::BTreeSet, error::Error};

use super::{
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
    types::{Type, TypeKind},
};

type RuleResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// The Boolean part of HOL Zero's CoreThry, using OpenTheory definitions.
pub struct CoreTheory {
    truth_definition: Theorem,
    falsity_definition: Theorem,
    negation_definition: Theorem,
    disjunction_definition: Theorem,
    existential_definition: Theorem,
    implication: ImplicationRules,
    universal: UniversalRules,
}

impl CoreTheory {
    /// Load the defining theorems exported by the standard bool-def article.
    pub fn from_bool_def(article: &ReadArticle) -> RuleResult<Self> {
        Self::from_definitions(|name| boolean_definition(article, name))
    }

    /// Load Boolean definitions from a replayed package that exports bool-def.
    pub fn from_theorems(imports: &ObjectThms) -> RuleResult<Self> {
        Self::from_definitions(|name| {
            find_boolean_definition(
                imports
                    .proofs()
                    .filter_map(|(_, proof)| proof.data().theorem().ok()),
                name,
            )
        })
    }

    fn from_definitions(definition: impl Fn(&str) -> RuleResult<Theorem>) -> RuleResult<Self> {
        let truth_definition = definition("T")?;
        let truth = prove_truth(&truth_definition)?;
        Ok(Self {
            truth_definition,
            falsity_definition: definition("F")?,
            negation_definition: definition("~")?,
            disjunction_definition: definition("\\/")?,
            existential_definition: definition("?")?,
            implication: ImplicationRules {
                conjunction: ConjunctionRules {
                    truth: truth.clone(),
                    conjunction: definition("/\\")?,
                },
                implication: definition("==>")?,
            },
            universal: UniversalRules {
                truth,
                forall: definition("!")?,
            },
        })
    }

    pub fn truth_definition(&self) -> &Theorem {
        &self.truth_definition
    }

    pub fn truth(&self) -> &Theorem {
        &self.universal.truth
    }

    pub(super) fn falsity_definition(&self) -> &Theorem {
        &self.falsity_definition
    }

    pub(super) fn negation_definition(&self) -> &Theorem {
        &self.negation_definition
    }

    pub(super) fn disjunction_definition(&self) -> &Theorem {
        &self.disjunction_definition
    }

    pub fn conjunction_definition(&self) -> &Theorem {
        &self.conjunction_rules().conjunction
    }

    pub fn implication_definition(&self) -> &Theorem {
        &self.implication.implication
    }

    pub fn universal_definition(&self) -> &Theorem {
        &self.universal.forall
    }

    pub fn existential_definition(&self) -> &Theorem {
        &self.existential_definition
    }

    /// Recover the defining theorem from the constant's recorded defineConst.
    pub fn injective_definition(function_def: &ReadArticle) -> RuleResult<Theorem> {
        function_definition(function_def, "injective")
    }

    pub fn conjunction_rules(&self) -> &ConjunctionRules {
        &self.implication.conjunction
    }

    pub fn implication_rules(&self) -> &ImplicationRules {
        &self.implication
    }

    pub fn universal_rules(&self) -> &UniversalRules {
        &self.universal
    }

    /// Derive the statement of HZ's implication antisymmetry axiom.
    pub fn implication_antisymmetry(&self) -> RuleResult<Theorem> {
        let p = Variable::new(Name::global("p"), Type::bool());
        let q = Variable::new(Name::global("q"), Type::bool());
        let lhs = Term::variable(p.clone());
        let rhs = Term::variable(q.clone());
        let (implies, _) = equation(self.implication_definition())?;
        let forward = Term::apply_many(implies.clone(), [lhs.clone(), rhs.clone()])?;
        let backward = Term::apply_many(implies.clone(), [rhs.clone(), lhs.clone()])?;

        let proved_q = self
            .implication
            .mp(&Theorem::assume(forward.clone())?, &Theorem::assume(lhs)?)?;
        let proved_p = self
            .implication
            .mp(&Theorem::assume(backward.clone())?, &Theorem::assume(rhs)?)?;
        let equality = Theorem::deduct_antisym(&proved_p, &proved_q)?;
        let backward_implies_equality = self.implication.disch(backward, &equality)?;
        let both_imply_equality = self
            .implication
            .disch(forward, &backward_implies_equality)?;
        let for_q = self.universal.gen(q, &both_imply_equality)?;
        self.universal.gen(p, &for_q)
    }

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
        let specialized = self.universal.spec(function.clone(), &instantiated)?;
        // Keep the input's exact binder spelling in the resulting equation.
        Ok(rule::trans(&Theorem::refl(term.clone())?, &specialized)?)
    }

    fn eta_function_type<'a>(&self, theorem: &'a Theorem) -> Option<&'a Type> {
        if !theorem.hypotheses().is_empty() {
            return None;
        }
        let (variable, equality) = self.universal.dest_forall(theorem.conclusion())?;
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

    /// Define a fresh function from an optionally quantified equation with
    /// distinct variables or nested pair patterns. Include the pair-def
    /// exports in the symbol context when using pair patterns.
    pub fn new_fun_definition(
        &self,
        input: &Term,
        imports: &ObjectThms,
    ) -> RuleResult<FunctionDefinition> {
        let (quantified, body) = self.universal.strip_forall(input);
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
            .then(|| PairRules::from_theorems(&self.universal, imports))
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
                self.universal.gen(variable.clone(), &theorem)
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

/// The Boolean definitions needed for HOL Zero's implication rules.
pub struct ImplicationRules {
    conjunction: ConjunctionRules,
    implication: Theorem,
}

impl ImplicationRules {
    /// Select the defining equations from the standard OpenTheory bool-def article.
    pub fn from_bool_def(article: &ReadArticle) -> RuleResult<Self> {
        Ok(Self {
            conjunction: ConjunctionRules::from_bool_def(article)?,
            implication: boolean_definition(article, "==>")?,
        })
    }

    /// Discharge an antecedent, removing it from the hypotheses if present.
    pub fn disch(&self, antecedent: Term, theorem: &Theorem) -> RuleResult<Theorem> {
        let assumed = Theorem::assume(antecedent.clone())?;
        let consequent = theorem.conclusion().clone();
        let conjunction = self.conjunction.conj(&assumed, theorem)?;
        let from_conjunction = self
            .conjunction
            .conjunct1(&Theorem::assume(conjunction.conclusion().clone())?)?;
        // The two directions establish (p /\ q) = p while discharging p.
        let equality = Theorem::deduct_antisym(&conjunction, &from_conjunction)?;
        let definition = expand_binary(&self.implication, antecedent, consequent)?;
        Ok(Theorem::eq_mp(&rule::sym(&definition)?, &equality)?)
    }

    /// Apply an implication to a theorem proving its antecedent.
    pub fn mp(&self, implication: &Theorem, antecedent: &Theorem) -> RuleResult<Theorem> {
        let (premise, consequent) = self.implication_sides(implication)?;
        let definition = expand_binary(&self.implication, premise.clone(), consequent.clone())?;
        let equality = Theorem::eq_mp(&definition, implication)?;
        let conjunction = Theorem::eq_mp(&rule::sym(&equality)?, antecedent)?;
        self.conjunction.conjunct2(&conjunction)
    }

    /// Move the antecedent of an implication into the hypotheses.
    pub fn undisch(&self, implication: &Theorem) -> RuleResult<Theorem> {
        let (premise, _) = self.implication_sides(implication)?;
        self.mp(implication, &Theorem::assume(premise.clone())?)
    }

    /// Add a Boolean hypothesis without changing the theorem's conclusion.
    pub fn add_asm(&self, hypothesis: Term, theorem: &Theorem) -> RuleResult<Theorem> {
        self.undisch(&self.disch(hypothesis, theorem)?)
    }

    pub(super) fn implication_sides<'a>(
        &self,
        theorem: &'a Theorem,
    ) -> RuleResult<(&'a Term, &'a Term)> {
        binary_operands(theorem.conclusion(), equation(&self.implication)?.0)
            .ok_or_else(|| "expected an implication theorem".into())
    }
}

/// Conjunction introduction and elimination over the OpenTheory Boolean theory.
pub struct ConjunctionRules {
    truth: Theorem,
    conjunction: Theorem,
}

impl ConjunctionRules {
    /// Load the definitions of truth and conjunction from the bool-def article.
    pub fn from_bool_def(article: &ReadArticle) -> RuleResult<Self> {
        Ok(Self {
            truth: truth_theorem(article)?,
            conjunction: boolean_definition(article, "/\\")?,
        })
    }

    /// Prove the conjunction of two conclusions under their combined hypotheses.
    pub fn conj(&self, left: &Theorem, right: &Theorem) -> RuleResult<Theorem> {
        let p = left.conclusion();
        let q = right.conclusion();
        let definition = expand_binary(&self.conjunction, p.clone(), q.clone())?;
        let (function, _) = equation_term(equation(&definition)?.1)?;
        let TermKind::Abstraction(binder, _) = function.kind() else {
            return Err("expected an abstraction in the conjunction definition".into());
        };

        // Choose a binder fresh in the input so abstraction cannot capture a
        // variable in a hypothesis.
        let used = left
            .hypotheses()
            .iter()
            .chain(right.hypotheses())
            .chain([p, q, self.truth.conclusion()])
            .flat_map(Term::free_variables)
            .collect::<BTreeSet<_>>();
        let binder = (0..)
            .map(|index| Variable::new(Name::global(format!("f{index}")), binder.ty.clone()))
            .find(|variable| !used.contains(variable))
            .expect("the input has finitely many free variables");

        let left_eq = Theorem::deduct_antisym(left, &self.truth)?;
        let right_eq = Theorem::deduct_antisym(right, &self.truth)?;
        let applied = mk_bin_rule(Term::variable(binder.clone()), &left_eq, &right_eq)?;
        let equality = Theorem::abs(binder, &applied)?;
        let conjunction = Theorem::eq_mp(&rule::sym(&definition)?, &equality)?;
        let truth = self.truth.conclusion();
        if left
            .hypotheses()
            .iter()
            .chain(right.hypotheses())
            .any(|hypothesis| hypothesis.alpha_eq(truth))
        {
            // Deduction antisymmetry can discharge truth when forming operand equalities.
            return Ok(rule::prove_hyp(
                &Theorem::assume(truth.clone())?,
                &conjunction,
            )?);
        }
        Ok(conjunction)
    }

    /// Prove the left conjunct under the original hypotheses.
    pub fn conjunct1(&self, conjunction: &Theorem) -> RuleResult<Theorem> {
        self.project(conjunction, false)
    }

    /// Prove the right conjunct under the original hypotheses.
    pub fn conjunct2(&self, conjunction: &Theorem) -> RuleResult<Theorem> {
        self.project(conjunction, true)
    }

    fn project(&self, conjunction: &Theorem, take_right: bool) -> RuleResult<Theorem> {
        let (left, right) =
            binary_operands(conjunction.conclusion(), equation(&self.conjunction)?.0)
                .ok_or("expected a conjunction theorem")?;
        let definition = expand_binary(&self.conjunction, left.clone(), right.clone())?;
        // Conjunction equates two functions. Applying the same projection
        // to each yields an equality between the selected operand and truth.
        let functions = Theorem::eq_mp(&definition, conjunction)?;
        let a = Variable::new(Name::global("a"), Type::bool());
        let b = Variable::new(Name::global("b"), Type::bool());
        let selected = if take_right { b.clone() } else { a.clone() };
        let projection = Term::abstract_over(a, Term::abstract_over(b, Term::variable(selected)));
        let applied = rule::rator(&functions, projection.clone())?;
        let (with_operands, with_truth) = equation(&applied)?;
        let reduce = |term: &Term, p, q| -> RuleResult<Theorem> {
            let outer = Theorem::beta_conv(term.clone())?;
            let inner = beta2(projection.clone(), p, q)?;
            Ok(rule::trans(&outer, &inner)?)
        };
        let operands = reduce(with_operands, left.clone(), right.clone())?;
        let truth = self.truth.conclusion();
        let truth_result = reduce(with_truth, truth.clone(), truth.clone())?;
        let selected_eq_truth = rule::trans(
            &rule::trans(&rule::sym(&operands)?, &applied)?,
            &truth_result,
        )?;
        Ok(Theorem::eq_mp(
            &rule::sym(&selected_eq_truth)?,
            &self.truth,
        )?)
    }
}

fn binary_operands<'a>(term: &'a Term, expected: &Term) -> Option<(&'a Term, &'a Term)> {
    let (operator, left, right) = term.as_binary_application()?;
    (operator == expected).then_some((left, right))
}

/// Lift two equalities through a fixed curried binary function.
pub fn mk_bin_rule(function: Term, left: &Theorem, right: &Theorem) -> RuleResult<Theorem> {
    let partial = rule::rand(function, left)?;
    Ok(Theorem::app(&partial, right)?)
}

/// Universal introduction and elimination derived from the OpenTheory Boolean definitions.
pub struct UniversalRules {
    truth: Theorem,
    forall: Theorem,
}

impl UniversalRules {
    /// Load the definitions of truth and universal quantification from the bool-def article.
    pub fn from_bool_def(article: &ReadArticle) -> RuleResult<Self> {
        Ok(Self {
            truth: truth_theorem(article)?,
            forall: boolean_definition(article, "!")?,
        })
    }

    /// Return the variable and body of one explicit universal binder.
    pub fn dest_forall<'a>(&self, term: &'a Term) -> Option<(&'a Variable, &'a Term)> {
        let (_, variable, body) = self.forall_abstraction(term)?;
        Some((variable, body))
    }

    /// Peel off the leading universal binders, outermost first.
    pub fn strip_forall<'a>(&self, term: &'a Term) -> (Vec<&'a Variable>, &'a Term) {
        let mut variables = Vec::new();
        let mut body = term;
        while let Some((variable, inner)) = self.dest_forall(body) {
            variables.push(variable);
            body = inner;
        }
        (variables, body)
    }

    /// Specialize a universally quantified theorem at a term of the binder's type.
    pub fn spec(&self, term: Term, theorem: &Theorem) -> RuleResult<Theorem> {
        let (predicate, _, _) = self
            .forall_abstraction(theorem.conclusion())
            .ok_or("expected a universally quantified theorem with an explicit binder")?;
        let definition = self.expand_forall(predicate.clone())?;
        let functions = Theorem::eq_mp(&definition, theorem)?;
        let eq_truth = beta_apply(&functions, &Theorem::refl(term)?)?;
        Ok(Theorem::eq_mp(&rule::sym(&eq_truth)?, &self.truth)?)
    }

    /// Generalize over a variable that does not occur free in any hypothesis.
    pub fn gen(&self, variable: Variable, theorem: &Theorem) -> RuleResult<Theorem> {
        let predicate = Term::abstract_over(variable.clone(), theorem.conclusion().clone());
        let mut eq_truth = Theorem::deduct_antisym(theorem, &self.truth)?;
        let truth = self.truth.conclusion();
        if theorem.hypotheses().iter().any(|hyp| hyp.alpha_eq(truth)) {
            // Deduction antisymmetry discharges truth, but GEN preserves the hypotheses.
            eq_truth = rule::prove_hyp(&Theorem::assume(truth.clone())?, &eq_truth)?;
        }
        let functions = Theorem::abs(variable, &eq_truth)?;
        let definition = self.expand_forall(predicate)?;
        Ok(Theorem::eq_mp(&rule::sym(&definition)?, &functions)?)
    }

    /// From equality of Boolean bodies, prove equality under universal quantification.
    pub fn mk_forall_rule(&self, variable: Variable, theorem: &Theorem) -> RuleResult<Theorem> {
        let predicates = Theorem::abs(variable, theorem)?;
        let (left, _) = equation(&predicates)?;
        let definition = self.instantiate_forall_definition(left.ty())?;
        let (forall, _) = equation(&definition)?;
        Ok(rule::rand(forall.clone(), &predicates)?)
    }

    fn forall_abstraction<'a>(&self, term: &'a Term) -> Option<(&'a Term, &'a Variable, &'a Term)> {
        let (forall, _) = self.forall.conclusion().as_equality()?;
        let TermKind::Constant(expected, _) = forall.kind() else {
            return None;
        };
        let TermKind::Application(operator, predicate) = term.kind() else {
            return None;
        };
        let (TermKind::Constant(actual, _), TermKind::Abstraction(variable, body)) =
            (operator.kind(), predicate.kind())
        else {
            return None;
        };
        (actual == expected && term.is_bool() && body.is_bool())
            .then_some((predicate, variable, body))
    }

    fn instantiate_forall_definition(&self, predicate_type: &Type) -> RuleResult<Theorem> {
        let (operator, _) = equation(&self.forall)?;
        let types = TypeSubst::match_type(
            operator.ty(),
            &Type::function(predicate_type.clone(), Type::bool()),
        )?;
        Ok(self.forall.subst(&TermSubst::new(types, [])?)?)
    }

    fn expand_forall(&self, predicate: Term) -> RuleResult<Theorem> {
        let definition = self.instantiate_forall_definition(predicate.ty())?;
        let application = rule::rator(&definition, predicate)?;
        let (_, right) = equation(&application)?;
        Ok(rule::trans(
            &application,
            &Theorem::beta_conv(right.clone())?,
        )?)
    }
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
    fn select_witness(&self, existence: &Theorem) -> RuleResult<Theorem> {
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

struct SubstitutionSite<'a> {
    pattern: &'a Term,
    free: BTreeSet<Variable>,
    placeholder: Variable,
}

fn term_variable_names(term: &Term) -> BTreeSet<Name> {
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

fn substitution_body<'a>(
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

fn beta_apply(functions: &Theorem, arguments: &Theorem) -> RuleResult<Theorem> {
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

fn truth_theorem(article: &ReadArticle) -> RuleResult<Theorem> {
    prove_truth(&boolean_definition(article, "T")?)
}

fn prove_truth(definition: &Theorem) -> RuleResult<Theorem> {
    let (_, right) = equation(definition)?;
    let (identity, _) = equation_term(right)?;
    Ok(Theorem::eq_mp(
        &rule::sym(definition)?,
        &Theorem::refl(identity.clone())?,
    )?)
}

fn equation_term(term: &Term) -> RuleResult<(&Term, &Term)> {
    term.as_equality().ok_or_else(|| "expected equality".into())
}

fn equation(theorem: &Theorem) -> RuleResult<(&Term, &Term)> {
    equation_term(theorem.conclusion())
}

fn boolean_definition(article: &ReadArticle, name: &str) -> RuleResult<Theorem> {
    find_boolean_definition(article.exports.values().map(|export| &export.theorem), name)
}

fn find_boolean_definition<'a>(
    theorems: impl IntoIterator<Item = &'a Theorem>,
    name: &str,
) -> RuleResult<Theorem> {
    let name = Name::new(vec!["Data".into(), "Bool".into()], name);
    theorems
        .into_iter()
        .find(|theorem| {
            theorem.hypotheses().is_empty()
                && theorem.axioms().is_empty()
                && equation(theorem).is_ok_and(|(left, right)| {
                    matches!(left.kind(), TermKind::Constant(constant, _)
                        if constant.name() == &name
                            && matches!(constant.provenance(),
                                super::term::ConstantProvenance::Definition(body) if body == right))
                })
        })
        .cloned()
        .ok_or_else(|| format!("missing {name} definition").into())
}

fn expand_binary(definition: &Theorem, left: Term, right: Term) -> RuleResult<Theorem> {
    list_app_beta_rhs_rule(definition, [left, right])
}

fn beta2(function: Term, left: Term, right: Term) -> RuleResult<Theorem> {
    let first = Theorem::beta_conv(Term::apply(function, left)?)?;
    let (_, reduced) = equation(&first)?;
    let second = Theorem::beta_conv(Term::apply(reduced.clone(), right.clone())?)?;
    Ok(rule::trans(&rule::rator(&first, right)?, &second)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::sequent::Sequent;

    fn variable(name: &str) -> Variable {
        Variable::new(Name::global(name), Type::ind())
    }

    fn assumed_equality(left: Term, right: Term) -> Theorem {
        Theorem::assume(Term::equality(left, right).unwrap()).unwrap()
    }

    #[test]
    fn alpha_conv_renames_an_inner_binder_to_avoid_capture() {
        let x = variable("x");
        let y = variable("y");
        let z = variable("z");
        let input = Term::abstract_many(
            [x.clone(), y.clone()].into_iter(),
            Term::variable(x.clone()),
        );
        let conversion = alpha_conv(y.clone(), input.clone()).unwrap();
        let (left, right) = equation(&conversion).unwrap();
        let expected = Term::abstract_many([y.clone(), z].into_iter(), Term::variable(y.clone()));
        assert_eq!(left, &input);
        assert!(right.alpha_eq(&expected));
        assert!(conversion.axioms().is_empty());
        assert!(conversion.hypotheses().is_empty());
        assert!(alpha_conv(y.clone(), Term::abstract_over(x, Term::variable(y))).is_err());
        assert!(alpha_link_conv(input, Term::variable(variable("a"))).is_err());
    }

    #[test]
    fn application_beta_rules_cover_one_side_or_both_in_order() {
        let a = Term::variable(variable("a"));
        let b = Term::variable(variable("b"));
        let x = variable("x");
        let y = variable("y");
        let first = Term::abstract_many(
            [x.clone(), y.clone()].into_iter(),
            Term::variable(x.clone()),
        );
        let second = Term::abstract_many([x, y.clone()].into_iter(), Term::variable(y));
        let equality = assumed_equality(first.clone(), second.clone());
        let fixed = Term::variable(Variable::new(Name::global("f"), first.ty().clone()));
        let definition = assumed_equality(fixed.clone(), first);
        let rhs = list_app_beta_rhs_rule(&definition, [a.clone(), b.clone()]).unwrap();
        let both = list_app_beta_rule(&equality, [a.clone(), b.clone()]).unwrap();

        assert_eq!(
            rhs.conclusion(),
            &Term::equality(
                Term::apply_many(fixed, [a.clone(), b.clone()]).unwrap(),
                a.clone()
            )
            .unwrap()
        );
        assert_eq!(rhs.hypotheses(), definition.hypotheses());
        assert_eq!(both.conclusion(), &Term::equality(a.clone(), b).unwrap());
        assert_eq!(both.hypotheses(), equality.hypotheses());
        assert!(app_beta_rule(&definition, a).is_err());
    }

    #[test]
    fn list_eq_trans_rule_checks_intermediate_terms() {
        let x = Term::variable(variable("x"));
        let y = Term::variable(variable("y"));
        let z = Term::variable(variable("z"));
        let xy = assumed_equality(x.clone(), y.clone());
        let yz = assumed_equality(y, z.clone());
        let result = list_eq_trans_rule(&[xy.clone(), yz.clone()]).unwrap();
        assert_eq!(result.conclusion(), &Term::equality(x, z).unwrap());
        assert_eq!(result.hypotheses().len(), 2);
        assert!(list_eq_trans_rule(&[yz, xy]).is_err());
        assert!(list_eq_trans_rule(&[]).is_err());
    }

    #[test]
    fn subs_rule_rewrites_only_the_conclusion_and_unions_hypotheses() {
        let x = Term::variable(variable("x"));
        let y = Term::variable(variable("y"));
        let predicate = Term::variable(Variable::new(
            Name::global("P"),
            Type::function(Type::ind(), Type::bool()),
        ));
        let px = Term::apply(predicate.clone(), x.clone()).unwrap();
        let py = Term::apply(predicate, y.clone()).unwrap();
        let equality = assumed_equality(x, y);
        let original = Theorem::assume(px.clone()).unwrap();

        let rewritten = subs_rule(std::slice::from_ref(&equality), &original).unwrap();
        assert_eq!(
            rewritten.sequent(),
            &Sequent::new([px, equality.conclusion().clone()], py.clone()).unwrap()
        );
        assert!(rewritten.axioms().is_empty());
        assert!(conv_rule(|_| Ok(Theorem::refl(py)?), &original).is_err());
    }

    #[test]
    fn subst_conv_rewrites_only_the_marked_occurrence() {
        let hole = variable("u");
        let x = Term::variable(variable("x"));
        let y = Term::variable(variable("y"));
        let z = Term::variable(variable("z"));
        let template = Term::equality(Term::variable(hole.clone()), x.clone()).unwrap();
        let input = Term::equality(x.clone(), x.clone()).unwrap();
        let xy = assumed_equality(x.clone(), y.clone());
        let xz = Theorem::axiom(
            Sequent::new([], Term::equality(x.clone(), z.clone()).unwrap()).unwrap(),
        );

        let converted =
            subst_conv(&[(hole.clone(), xy.clone())], template.clone(), &input).unwrap();
        let expected = Term::equality(y, x.clone()).unwrap();
        assert_eq!(equation(&converted).unwrap(), (&input, &expected));
        assert_eq!(converted.hypotheses(), &[xy.conclusion().clone()]);

        let bindings = [(hole.clone(), xy), (hole, xz.clone())];
        let converted = subst_conv(&bindings, template.clone(), &input).unwrap();
        let expected = Term::equality(z, x).unwrap();
        assert_eq!(equation(&converted).unwrap(), (&input, &expected));
        assert_eq!(converted.hypotheses(), bindings[0].1.hypotheses());
        assert_eq!(converted.axioms(), xz.axioms());
        assert!(subst_conv(&bindings, template, &expected).is_err());
    }

    #[test]
    fn subst_conv_accepts_alpha_equivalent_input_and_avoids_capture() {
        let hole = variable("u");
        let x = variable("x");
        let y = Term::variable(variable("y"));
        let x_term = Term::variable(x.clone());
        let template = Term::abstract_over(x.clone(), Term::variable(hole.clone()));
        let input = Term::abstract_over(variable("z"), y.clone());
        let equality = assumed_equality(y, x_term.clone());

        let converted = subst_conv(&[(hole, equality)], template, &input).unwrap();
        let (left, right) = equation(&converted).unwrap();
        assert!(left.alpha_eq(&input));
        assert!(right.alpha_eq(&Term::abstract_over(variable("z"), x_term)));
        assert_eq!(right.free_variables(), BTreeSet::from([x]));
    }

    #[test]
    fn subs_conv_prefers_outer_matches_in_one_pass_and_keeps_all_dependencies() {
        let x = Term::variable(variable("x"));
        let y = Term::variable(variable("y"));
        let z = Term::variable(variable("z"));
        let w = Term::variable(variable("w"));
        let f = Term::variable(Variable::new(
            Name::global("f"),
            Type::function(Type::ind(), Type::ind()),
        ));
        let fx = Term::apply(f, x.clone()).unwrap();
        let inner = assumed_equality(x, y);
        let outer = assumed_equality(fx.clone(), z.clone());
        let next = Theorem::axiom(Sequent::new([], Term::equality(z.clone(), w).unwrap()).unwrap());

        let actual = subs_conv(&[inner.clone(), outer.clone(), next.clone()], fx.clone()).unwrap();
        assert_eq!(
            actual.sequent(),
            &Sequent::new(
                [inner.conclusion().clone(), outer.conclusion().clone()],
                Term::equality(fx, z).unwrap(),
            )
            .unwrap(),
        );
        assert_eq!(actual.axioms(), next.axioms());
    }

    #[test]
    fn subs_conv_rewrites_free_occurrences_without_capture() {
        let binder = variable("x");
        let x = Term::variable(binder.clone());
        let y = Term::variable(variable("y"));
        let z = Term::variable(variable("z"));
        let input = Term::abstract_over(binder, Term::equality(x.clone(), y.clone()).unwrap());
        let rules = [
            assumed_equality(x.clone(), z),
            assumed_equality(y, x.clone()),
        ];

        let actual = subs_conv(&rules, input.clone()).unwrap();
        let (left, right) = equation(&actual).unwrap();
        let fresh = variable("fresh");
        let expected = Term::abstract_over(
            fresh.clone(),
            Term::equality(Term::variable(fresh), x.clone()).unwrap(),
        );
        assert_eq!(left, &input);
        assert!(right.alpha_eq(&expected));
        assert_eq!(right.free_variables(), x.free_variables());
    }

    #[test]
    fn subs_conv_uses_the_first_alpha_equivalent_rule_and_keeps_input_spelling() {
        let identity = |name| {
            let binder = variable(name);
            Term::abstract_over(binder.clone(), Term::variable(binder))
        };
        let function_type = Type::function(Type::ind(), Type::ind());
        let f = Term::variable(Variable::new(Name::global("f"), function_type.clone()));
        let g = Term::variable(Variable::new(Name::global("g"), function_type));
        let rules = [
            assumed_equality(identity("x"), f.clone()),
            assumed_equality(identity("y"), g),
        ];
        let input = identity("z");

        let actual = subs_conv(&rules, input.clone()).unwrap();
        assert_eq!(equation(&actual).unwrap(), (&input, &f));
        assert_eq!(actual.hypotheses().len(), 2);
    }
}
