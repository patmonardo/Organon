//! Shared option constructors and datatype facts modeled on H4's TypeBase.

use super::{CoreTheory, RuleResult};
use crate::ml::hol::{
    name::Name,
    object_thms::ObjectThms,
    sequent::Sequent,
    term::{Constant, Term, TermKind, Variable},
    theorem::Theorem,
    types::{Type, TypeOp},
};

/// The option slice of H4's TypeBase, using the standard OpenTheory exports.
/// The case equations are required. The other facts are available when their
/// articles were imported as well.
pub struct OptionDatatype {
    operator: TypeOp,
    none: Constant,
    some: Constant,
    case: Constant,
    case_equations: [Theorem; 2],
    cases: Option<Theorem>,
    distinctness: Option<Theorem>,
    injectivity: Option<Theorem>,
    induction: Option<Theorem>,
}

impl OptionDatatype {
    pub fn from_theorems(core: &CoreTheory, imports: &ObjectThms) -> RuleResult<Self> {
        let option_name = |name| Name::new(vec!["Data".into(), "Option".into()], name);
        let operator = imports
            .peek_type_op(&option_name("option"))
            .ok_or("missing OpenTheory option type")?
            .data()
            .type_operator()?
            .clone();
        let constant = |name: Name| -> RuleResult<Constant> {
            Ok(imports
                .peek_const(&name)
                .ok_or_else(|| format!("missing OpenTheory constant {name}"))?
                .data()
                .constant()?
                .clone())
        };
        let none = constant(option_name("none"))?;
        let some = constant(option_name("some"))?;
        let case = constant(Name::new(
            vec!["Data".into(), "Option".into(), "case".into(), "none".into()],
            "some",
        ))?;

        // Build the polymorphic statements exported by option-def,
        // option-thm and option-dest-def. Sequent lookup ignores binder names.
        let a = Type::variable(Name::global("A"));
        let b = Type::variable(Name::global("B"));
        let option = Type::operator(operator.clone(), vec![a.clone()]);
        let variable = |name, ty| Term::variable(Variable::new(Name::global(name), ty));
        let x = variable("x", option.clone());
        let u = variable("u", a.clone());
        let v = variable("v", a.clone());
        let fallback = variable("b", b.clone());
        let success = variable("f", Type::function(a.clone(), b.clone()));
        let p = variable("p", Type::function(option.clone(), Type::bool()));
        let n = Term::constant(none.clone(), option.clone());
        let s = Term::constant(some.clone(), Type::function(a.clone(), option.clone()));
        let su = Term::apply(s.clone(), u.clone())?;
        let sv = Term::apply(s, v.clone())?;
        let case_on =
            |input| option_case(&case, a.clone(), fallback.clone(), success.clone(), input);

        let forall = definition_head(core.universal_definition())?;
        let exists = definition_head(core.existential_definition())?;
        let quantify = |quantifier: &Term, variables: &[&Term], mut body| -> RuleResult<Term> {
            let TermKind::Constant(quantifier, _) = quantifier.kind() else {
                return Err("expected a quantifier constant".into());
            };
            for term in variables.iter().rev() {
                let TermKind::Variable(binder) = term.kind() else {
                    return Err("expected an option law binder".into());
                };
                let abstraction = Term::abstract_over(binder.clone(), body);
                let ty = Type::function(abstraction.ty().clone(), Type::bool());
                body = Term::apply(Term::constant(quantifier.clone(), ty), abstraction)?;
            }
            Ok(body)
        };
        let find = |statement| -> RuleResult<Option<Theorem>> {
            let sequent = Sequent::new([], statement)?;
            imports
                .peek_thm(&sequent)
                .map(|proof| Ok(proof.data().theorem()?.clone()))
                .transpose()
        };
        let all = |variables: &[&Term], body| quantify(forall, variables, body);
        let none_equation = find(all(
            &[&fallback, &success],
            Term::equality(case_on(n.clone())?, fallback.clone())?,
        )?)?
        .ok_or("missing OpenTheory option case equation for NONE")?;
        let some_equation = find(all(
            &[&fallback, &success, &u],
            Term::equality(
                case_on(su.clone())?,
                Term::apply(success.clone(), u.clone())?,
            )?,
        )?)?
        .ok_or("missing OpenTheory option case equation for SOME")?;

        let distinctness = find(all(
            &[&u],
            Term::apply(
                definition_head(core.negation_definition())?.clone(),
                Term::equality(su.clone(), n.clone())?,
            )?,
        )?)?;
        let injectivity = find(all(
            &[&u, &v],
            Term::equality(
                Term::equality(su.clone(), sv)?,
                Term::equality(u.clone(), v.clone())?,
            )?,
        )?)?;
        let cases = find(all(
            &[&x],
            Term::apply_many(
                definition_head(core.disjunction_definition())?.clone(),
                [
                    Term::equality(x.clone(), n.clone())?,
                    quantify(exists, &[&u], Term::equality(x.clone(), su.clone())?)?,
                ],
            )?,
        )?)?;
        let induction = find(all(
            &[&p],
            Term::apply_many(
                definition_head(core.implication_definition())?.clone(),
                [
                    Term::apply_many(
                        definition_head(core.conjunction_definition())?.clone(),
                        [
                            Term::apply(p.clone(), n)?,
                            all(&[&u], Term::apply(p.clone(), su)?)?,
                        ],
                    )?,
                    all(&[&x], Term::apply(p.clone(), x.clone())?)?,
                ],
            )?,
        )?)?;
        Ok(Self {
            operator,
            none,
            some,
            case,
            case_equations: [none_equation, some_equation],
            cases,
            distinctness,
            injectivity,
            induction,
        })
    }

    pub fn option_type(&self, payload: Type) -> Type {
        Type::operator(self.operator.clone(), vec![payload])
    }

    pub fn none(&self, payload: Type) -> Term {
        Term::constant(self.none.clone(), self.option_type(payload))
    }

    pub fn some_operator(&self, payload: Type) -> Term {
        let option = self.option_type(payload.clone());
        Term::constant(self.some.clone(), Type::function(payload, option))
    }

    pub fn some(&self, value: Term) -> RuleResult<Term> {
        Ok(Term::apply(self.some_operator(value.ty().clone()), value)?)
    }

    pub fn dest_some<'t>(&self, term: &'t Term) -> Option<&'t Term> {
        let TermKind::Application(operator, value) = term.kind() else {
            return None;
        };
        (operator == &self.some_operator(value.ty().clone())).then_some(value)
    }

    pub fn case(&self, fallback: Term, success: Term, input: Term) -> RuleResult<Term> {
        let Some((payload, _)) = success.ty().as_function() else {
            return Err("expected an option case branch function".into());
        };
        if input.ty() != &self.option_type(payload.clone()) {
            return Err("expected an option of the branch's input type".into());
        }
        option_case(&self.case, payload.clone(), fallback, success, input)
    }

    pub fn case_equations(&self) -> &[Theorem; 2] {
        &self.case_equations
    }

    pub(in crate::ml::hol) fn case_operator(&self) -> &Constant {
        &self.case
    }

    pub fn cases(&self) -> Option<&Theorem> {
        self.cases.as_ref()
    }

    pub fn distinctness(&self) -> Option<&Theorem> {
        self.distinctness.as_ref()
    }

    pub fn injectivity(&self) -> Option<&Theorem> {
        self.injectivity.as_ref()
    }

    pub fn induction(&self) -> Option<&Theorem> {
        self.induction.as_ref()
    }
}

fn option_case(
    case: &Constant,
    payload: Type,
    fallback: Term,
    success: Term,
    input: Term,
) -> RuleResult<Term> {
    let result = fallback.ty();
    let ty = Type::function(
        result.clone(),
        Type::function(
            Type::function(payload, result.clone()),
            Type::function(input.ty().clone(), result.clone()),
        ),
    );
    Ok(Term::apply_many(
        Term::constant(case.clone(), ty),
        [fallback, success, input],
    )?)
}

fn definition_head(definition: &Theorem) -> RuleResult<&Term> {
    definition
        .conclusion()
        .as_equality()
        .map(|(head, _)| head)
        .ok_or_else(|| "expected a defining equation".into())
}
