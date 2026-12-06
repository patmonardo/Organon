use std::collections::BTreeSet;

use super::equal::equation;
use super::*;
use crate::ml::hol::{
    name::Name,
    sequent::Sequent,
    term::{Term, Variable},
    theorem::Theorem,
    types::Type,
};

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
    let xz =
        Theorem::axiom(Sequent::new([], Term::equality(x.clone(), z.clone()).unwrap()).unwrap());

    let converted = subst_conv(&[(hole.clone(), xy.clone())], template.clone(), &input).unwrap();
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
