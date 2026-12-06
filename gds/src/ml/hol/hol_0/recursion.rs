//! Unary primitive recursion using the OpenTheory natural-number theorem.

use super::{
    app_beta_rhs_rule,
    bool::{binary_operands, find_boolean_definition},
    equal::{equation, equation_term, substitution_body, term_variable_names, SubstitutionSite},
    list_app_beta_rhs_rule, ConstantSpecification, CoreTheory, NaturalNumbers, RuleResult,
};
use crate::ml::hol::term_match::term_match;
use crate::ml::hol::{
    name::Name,
    object_thms::ObjectThms,
    rule,
    term::{Constant, Term, TermKind, Variable},
    term_subst::TermSubst,
    theorem::Theorem,
    type_subst::TypeSubst,
    types::Type,
};

/// A fresh constant and its proved zero and successor equations.
pub struct RecursiveFunctionDefinition {
    pub constant: Constant,
    pub equations: Theorem,
}

impl CoreTheory {
    /// Define a unary function from `f zero = base /\ !n. f (suc n) = step`.
    ///
    /// The successor clause may leave `n` implicit. Recursive occurrences
    /// must be applications to that predecessor. The imports must provide
    /// the Boolean and natural-number theorems for recursion and choice.
    pub fn new_recursive_fun_definition(
        &self,
        input: &Term,
        imports: &ObjectThms,
    ) -> RuleResult<RecursiveFunctionDefinition> {
        let symbols = NaturalNumbers::from_theorems(imports)?;
        let (conjunction, _) = equation(self.conjunction_definition())?;
        let clauses = Clauses::read(self, &symbols, conjunction, input)?;
        let step = clauses.step_function()?;

        let existence = self.natural_recursion_existence(
            &symbols,
            clauses.base.clone(),
            step.clone(),
            imports,
        )?;

        let mut specification = ConstantSpecification::from_theorems(imports)?;
        let (mut constants, laws) = specification
            .new_const_specification(std::slice::from_ref(&clauses.function.name), &existence)?;
        let constant = constants
            .pop()
            .ok_or("expected one specified recursive constant")?;
        let function = Term::constant(constant.clone(), clauses.function.ty.clone());
        let predecessor = Term::variable(clauses.predecessor.clone());
        let previous_value = Term::apply(function.clone(), predecessor.clone())?;

        let zero = self.conjunction_rules().conjunct1(&laws)?;
        let successor = self.conjunction_rules().conjunct2(&laws)?;
        let successor = self
            .universal_rules()
            .spec(predecessor.clone(), &successor)?;
        let evaluated =
            list_app_beta_rhs_rule(&Theorem::refl(step)?, [previous_value, predecessor])?;
        let successor = rule::trans(&successor, &evaluated)?;
        let successor = self
            .universal_rules()
            .gen(clauses.predecessor.clone(), &successor)?;
        let equations = self.conjunction_rules().conj(&zero, &successor)?;

        let expected_successor = bind(
            self.universal_definition(),
            clauses.predecessor.clone(),
            clauses.successor_equation.clone(),
        )?;
        let expected = Term::apply_many(
            conjunction.clone(),
            [clauses.zero_equation.clone(), expected_successor],
        )?;
        let substitute_name = TermSubst::monomorphic([(clauses.function.clone(), function)])?;
        let expected = substitute_name
            .apply(&expected)?
            .ok_or("missing recursive function in the equations")?;
        if !equations.conclusion().alpha_eq(&expected) {
            return Err(
                "the specialized recursion theorem does not establish the submitted equations"
                    .into(),
            );
        }
        Ok(RecursiveFunctionDefinition {
            constant,
            equations,
        })
    }

    fn existence_from_unique(
        &self,
        definition: &Theorem,
        theorem: &Theorem,
    ) -> RuleResult<Theorem> {
        let TermKind::Application(operator, predicate) = theorem.conclusion().kind() else {
            return Err("expected a unique-existence theorem".into());
        };
        let (generic_operator, _) = equation(definition)?;
        let types = TypeSubst::match_type(generic_operator.ty(), operator.ty())?;
        let definition = definition.subst(&TermSubst::new(types, [])?)?;
        let expansion = app_beta_rhs_rule(&definition, predicate.clone())?;
        let both = Theorem::eq_mp(&expansion, theorem)?;
        self.conjunction_rules().conjunct1(&both)
    }

    pub(super) fn natural_recursion_existence(
        &self,
        symbols: &NaturalNumbers,
        base: Term,
        step: Term,
        imports: &ObjectThms,
    ) -> RuleResult<Theorem> {
        let unique_definition = find_boolean_definition(
            imports
                .proofs()
                .filter_map(|(_, proof)| proof.data().theorem().ok()),
            "?!",
        )?;
        let recursion = self.find_natural_recursion(symbols, &unique_definition, imports)?;
        let (generic_base, _) = self
            .universal_rules()
            .dest_forall(recursion.conclusion())
            .ok_or("expected the base parameter of the recursion theorem")?;
        let types = TypeSubst::match_type(&generic_base.ty, base.ty())?;
        let recursion = recursion.subst(&TermSubst::new(types, [])?)?;
        let specialized = self.universal_rules().spec(base, &recursion)?;
        let unique = self.universal_rules().spec(step, &specialized)?;
        self.existence_from_unique(&unique_definition, &unique)
    }

    /// Retrieve the polymorphic primitive recursion theorem from natural-thm.
    pub fn natural_recursion_theorem<'a>(
        &self,
        imports: &'a ObjectThms,
    ) -> RuleResult<&'a Theorem> {
        let symbols = NaturalNumbers::from_theorems(imports)?;
        let unique = find_boolean_definition(
            imports
                .proofs()
                .filter_map(|(_, proof)| proof.data().theorem().ok()),
            "?!",
        )?;
        self.find_natural_recursion(&symbols, &unique, imports)
    }

    fn find_natural_recursion<'a>(
        &self,
        symbols: &NaturalNumbers,
        unique_definition: &Theorem,
        imports: &'a ObjectThms,
    ) -> RuleResult<&'a Theorem> {
        let schema = symbols.recursion_schema(self, unique_definition)?;
        imports
            .proofs()
            .filter_map(|(_, proof)| proof.data().theorem().ok())
            .find(|theorem| {
                theorem.hypotheses().is_empty()
                    && theorem.conclusion().type_variables().len() == 1
                    && term_match(&schema, theorem.conclusion()).is_ok()
            })
            .ok_or_else(|| "missing the polymorphic recursion theorem from natural-thm".into())
    }
}

impl NaturalNumbers {
    fn recursion_schema(&self, core: &CoreTheory, unique_definition: &Theorem) -> RuleResult<Term> {
        let nat = self.ty().clone();
        let result = Type::variable(Name::global("A"));
        let base = Variable::new(Name::global("e"), result.clone());
        let step = Variable::new(
            Name::global("s"),
            Type::function(result.clone(), Type::function(nat.clone(), result.clone())),
        );
        let function = Variable::new(Name::global("f"), Type::function(nat.clone(), result));
        let predecessor = Variable::new(Name::global("n"), nat);
        let f = Term::variable(function.clone());
        let n = Term::variable(predecessor.clone());
        let zero = Term::equality(
            Term::apply(f.clone(), self.zero().clone())?,
            Term::variable(base.clone()),
        )?;
        let successor = Term::equality(
            Term::apply(f.clone(), self.mk_suc(n.clone())?)?,
            Term::apply_many(
                Term::variable(step.clone()),
                [Term::apply(f, n.clone())?, n],
            )?,
        )?;
        let forall = core.universal_definition();
        let successor = bind(forall, predecessor, successor)?;
        let (and, _) = equation(core.conjunction_definition())?;
        let clauses = Term::apply_many(and.clone(), [zero, successor])?;
        let existence = bind(unique_definition, function, clauses)?;
        bind(forall, base, bind(forall, step, existence)?)
    }
}

struct Clauses<'a> {
    function: &'a Variable,
    base: &'a Term,
    predecessor: &'a Variable,
    step_body: &'a Term,
    zero_equation: &'a Term,
    successor_equation: &'a Term,
}

impl<'a> Clauses<'a> {
    fn read(
        core: &CoreTheory,
        symbols: &NaturalNumbers,
        conjunction: &Term,
        input: &'a Term,
    ) -> RuleResult<Self> {
        let (zero_equation, successor) = binary_operands(input, conjunction)
            .ok_or("expected a conjunction of a zero equation and a successor equation")?;
        let (function, argument, base) = clause(zero_equation)?;
        if argument != symbols.zero() || !base.free_variables().is_empty() {
            return Err("expected a zero equation with a closed right side".into());
        }
        let (variables, successor_equation) = core.universal_rules().strip_forall(successor);
        let (other_function, argument, step_body) = clause(successor_equation)?;
        let predecessor_term = symbols
            .dest_suc(argument)
            .ok_or("expected the imported successor applied to a predecessor variable")?;
        let TermKind::Variable(predecessor) = predecessor_term.kind() else {
            return Err("expected a predecessor variable".into());
        };
        if function != other_function {
            return Err("the successor equation must define the same function".into());
        }
        if !variables.is_empty() && variables.as_slice() != [predecessor] {
            return Err("the successor equation may quantify only its predecessor".into());
        }
        Ok(Self {
            function,
            base,
            predecessor,
            step_body,
            zero_equation,
            successor_equation,
        })
    }

    fn step_function(&self) -> RuleResult<Term> {
        let call = Term::apply(
            Term::variable(self.function.clone()),
            Term::variable(self.predecessor.clone()),
        )?;
        let mut used = term_variable_names(self.step_body);
        used.insert(self.predecessor.name.clone());
        let name = (0..)
            .map(|index| Name::global(format!("hol0_rec_value{index}")))
            .find(|candidate| !used.contains(candidate))
            .expect("only finitely many variables occur in the step");
        let previous_value = Variable::new(name, call.ty().clone());
        let site = SubstitutionSite {
            pattern: &call,
            free: call.free_variables(),
            placeholder: previous_value.clone(),
        };
        let body = substitution_body(self.step_body, &[site], &mut Vec::new())?;
        let step =
            Term::abstract_many([previous_value, self.predecessor.clone()].into_iter(), body);
        if !step.free_variables().is_empty() {
            return Err(
                "the step may use only the predecessor and recursive calls on that predecessor"
                    .into(),
            );
        }
        Ok(step)
    }
}

fn clause(term: &Term) -> RuleResult<(&Variable, &Term, &Term)> {
    let (left, right) = equation_term(term)?;
    if let TermKind::Application(head, argument) = left.kind() {
        if let TermKind::Variable(function) = head.kind() {
            return Ok((function, argument, right));
        }
    }
    Err("each equation must apply the same fresh function variable to one argument".into())
}

pub(super) fn bind(definition: &Theorem, variable: Variable, body: Term) -> RuleResult<Term> {
    let (operator, _) = equation(definition)?;
    let predicate = Term::abstract_over(variable, body);
    let ty = Type::function(predicate.ty().clone(), Type::bool());
    let types = TypeSubst::match_type(operator.ty(), &ty)?;
    let instances = TermSubst::new(types, [])?;
    let operator = instances
        .apply(operator)?
        .unwrap_or_else(|| operator.clone());
    Ok(Term::apply(operator, predicate)?)
}
