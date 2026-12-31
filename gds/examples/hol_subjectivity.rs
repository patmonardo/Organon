//! What follows from a proposed division? Run with
//! cargo run --locked -p gds --example hol_subjectivity
//!
//! Companion to dataset_mf_marks. The reader supplies the grammatical
//! interpretation. HOL checks the inference for arbitrary unary predicates.

use gds::ml::hol::{
    article_version::ArticleVersion,
    hol_0::CoreTheory,
    hol_4::drule,
    name::Name,
    object_read,
    object_thms::ObjectThms,
    object_write,
    sequent::Sequent,
    term::{Term, Variable},
    theorem::Theorem,
    types::Type,
};
use serde::Serialize;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn predicate(name: &str) -> Variable {
    Variable::new(
        Name::global(name),
        Type::function(Type::ind(), Type::bool()),
    )
}

// Use the operators defined in the bundled OpenTheory article.
fn binary(definition: &Theorem, left: &Term, right: &Term) -> Result<Term> {
    let (operator, _) = definition
        .conclusion()
        .as_equality()
        .ok_or("expected a definition")?;
    Ok(Term::apply_many(
        operator.clone(),
        [left.clone(), right.clone()],
    )?)
}

// ⊢ ∀ P Q R x. (P x ∨ Q x) ⇒ (P x ⇒ R x) ⇒ (Q x ⇒ R x) ⇒ R x
fn prove_by_cases(core: &CoreTheory) -> Result<Theorem> {
    // Concept. Fix the predicates and a common subject.
    let [p, q, r] = ["P", "Q", "R"].map(predicate);
    let x = Variable::new(Name::global("x"), Type::ind());
    let at_x = |v: &Variable| Term::apply(Term::variable(v.clone()), Term::variable(x.clone()));
    let (px, qx, rx) = (at_x(&p)?, at_x(&q)?, at_x(&r)?);

    // Judgment. Make every premise visible as a hypothesis.
    let cases = binary(core.disjunction_definition(), &px, &qx)?;
    let left = binary(core.implication_definition(), &px, &rx)?;
    let right = binary(core.implication_definition(), &qx, &rx)?;

    // Syllogism. Each branch reaches R x through its own middle term.
    let imp = core.implication_rules();
    let via_p = imp.undisch(&Theorem::assume(left.clone())?)?;
    let via_q = imp.undisch(&Theorem::assume(right.clone())?)?;
    let mut proof = drule::disj_cases(core, &Theorem::assume(cases.clone())?, &via_p, &via_q)?;
    assert_eq!(
        proof.sequent(),
        &Sequent::new([cases.clone(), left.clone(), right.clone()], rx)?
    );

    // Discharge the premises into the statement and quantify over predicates too.
    for premise in [right, left, cases] {
        proof = imp.disch(premise, &proof)?;
    }
    for variable in [x, r, q, p] {
        proof = core.universal_rules().gen(variable, &proof)?;
    }
    Ok(proof)
}

#[derive(Serialize)]
struct Reading<'a> {
    genus: &'a str,
    members: [&'a str; 2],
    hypotheses: usize,
}

// Specialize the closed theorem, then recover every hypothesis needed for this reading.
fn read_token<'a>(
    core: &CoreTheory,
    theorem: &Theorem,
    first: &'a str,
    second: &'a str,
) -> Result<Reading<'a>> {
    let genus = "Noun";
    let [p, q, r] = [first, second, genus].map(|s| Term::variable(predicate(s)));
    let token = Term::variable(Variable::new(Name::global("token"), Type::ind()));
    let mut reading = theorem.clone();
    for term in [&p, &q, &r, &token] {
        reading = core.universal_rules().spec(term.clone(), &reading)?;
    }
    let at_token = |predicate| Term::apply(predicate, token.clone());
    let (p, q, r) = (at_token(p)?, at_token(q)?, at_token(r)?);
    let cases = binary(core.disjunction_definition(), &p, &q)?;
    let left = binary(core.implication_definition(), &p, &r)?;
    let right = binary(core.implication_definition(), &q, &r)?;
    let expected = Sequent::new([cases.clone(), left.clone(), right.clone()], r)?;

    let imp = core.implication_rules();
    let split = imp.mp(&reading, &Theorem::assume(cases)?)?;
    let left_rule = Theorem::assume(left)?;
    let partial = imp.mp(&split, &left_rule)?;
    if p != q {
        // The proper-noun rule cannot discharge the common-noun obligation.
        assert!(imp.mp(&partial, &left_rule).is_err());
    }
    let conclusion = imp.mp(&partial, &Theorem::assume(right)?)?;
    assert_eq!(conclusion.sequent(), &expected);
    assert!(conclusion.axioms().is_empty());
    Ok(Reading {
        genus,
        members: [first, second],
        hypotheses: conclusion.hypotheses().len(),
    })
}

fn describe(reading: &Reading<'_>) {
    let [first, second] = reading.members;
    let genus = reading.genus;
    println!("  Given {first}(x) ∨ {second}(x)");
    println!("  and   {first}(x) ⇒ {genus}(x)");
    if first != second {
        println!("  and   {second}(x) ⇒ {genus}(x)");
    }
    println!(
        "  infer {genus}(x) under {} hypotheses.",
        reading.hypotheses
    );
}

fn main() -> Result<()> {
    let definitions =
        object_read::read_text(include_str!("../src/ml/hol/theories/bool-def/bool-def.art"))?;
    let imports = ObjectThms::from_exports(definitions.exports.values())?;
    let article = object_write::derive_article(ArticleVersion::V6, &imports, || {
        prove_by_cases(&CoreTheory::from_bool_def(&definitions)?)
    })?;

    // Use only the replayed theorem for the application below.
    let replay = object_read::read_text(&article)?;
    assert_eq!(replay.exports.len(), 1);
    let theorem = &replay.exports.values().next().unwrap().theorem;
    assert!(theorem.hypotheses().is_empty() && theorem.axioms().is_empty());
    assert!(theorem.conclusion().free_variables().is_empty());
    let core = CoreTheory::from_bool_def(&definitions)?;
    let proposed = read_token(&core, theorem, "ProperNoun", "CommonNoun")?;
    let repeated = read_token(&core, theorem, "ProperNoun", "ProperNoun")?;
    if std::env::args().nth(1).as_deref() == Some("--json") {
        println!("{}", serde_json::to_string(&[proposed, repeated])?);
        return Ok(());
    }
    println!("Replayed  ⊢ ∀ P Q R x. (P x ∨ Q x) ⇒ (P x ⇒ R x) ⇒ (Q x ⇒ R x) ⇒ R x");
    println!("Two possible readings of a noun in “Rose picked a rose.”");
    describe(&proposed);
    println!("Repeat one predicate in both positions");
    describe(&repeated);
    println!("The inference still holds when the proposed division collapses.");
    Ok(())
}

#[test]
fn replay_and_check_both_readings() -> Result<()> {
    main()
}
