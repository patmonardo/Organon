use std::path::Path;

use super::CaseTheory;
use crate::ml::hol::{
    article_version::ArticleVersion,
    hol_2::{conjunction, Clause},
    interpretation::Interpretation,
    object_read, object_write,
    repository::Repository,
    theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
};
use crate::ml::hol::{
    hol_0::{boolean, CoreTheory, PairRules},
    hol_2::{decide_boolean_guard, equality, CaseProgram, CaseResult, Pattern},
    name::Name,
    term::{Term, Variable},
    theorem::Theorem,
    types::Type,
};

#[test]
fn case_laws_and_quantified_lowering_replay() -> CaseResult<()> {
    let repository =
        Repository::open_source(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories"))?;
    let base = repository.import(
        &mut TheoryGraph::default(),
        &Specification {
            package: PackageId {
                name: "base".into(),
                version: vec![1, 221],
            },
            checksum: None,
            imports: Default::default(),
            interpretation: Interpretation::natural(),
        },
    )?;
    let imports = base.article().thms(&NativeTheoryBackend);
    let core = CoreTheory::from_theorems(imports)?;
    let pairs = PairRules::from_theorems(core.universal_rules(), imports)?;
    let theory = CaseTheory::from_theorems(&core, &pairs, imports)?;
    let m = Variable::new(Name::global("mentions_graph"), Type::bool());
    let l = Variable::new(Name::global("long_enough"), Type::bool());
    let guard = Term::apply_many(
        conjunction(&core)?.clone(),
        [Term::variable(m.clone()), Term::variable(l.clone())],
    )?;
    let truth = boolean(&core, true)?;
    let falsity = boolean(&core, false)?;
    let input_type = pairs.product_type(Type::bool(), Type::bool());
    let first = Clause {
        pattern: Pattern::pair(Pattern::Bind(m.clone()), Pattern::Bind(l.clone())),
        guard: Some(guard.clone()),
        body: truth.clone(),
    };
    let fallback = Clause {
        pattern: Pattern::Wildcard(input_type.clone()),
        guard: None,
        body: falsity.clone(),
    };
    let program = CaseProgram::new(
        &pairs,
        input_type.clone(),
        Type::bool(),
        vec![first.clone(), fallback],
    )?;

    let prove = || theory.prove_pair_fallback(&program);
    let preservation = prove()?;
    let replay =
        |theorem: &Theorem, derive: &dyn Fn() -> CaseResult<Theorem>| -> CaseResult<Theorem> {
            let article = object_write::derive_article(ArticleVersion::V6, imports, derive)?;
            let checked = object_read::read_text(&article)?;
            assert_eq!(checked.exports.len(), 1);
            let proof = &checked.exports.values().next().unwrap().theorem;
            assert_eq!(proof.axioms(), theorem.axioms());
            assert_eq!(proof.hypotheses().len(), theorem.hypotheses().len());
            Ok(proof.clone())
        };
    let option = &theory.option;
    assert!(option.cases().is_some(), "option cases theorem");
    assert!(option.induction().is_some(), "option induction theorem");
    assert!(
        option.distinctness().is_some(),
        "option distinctness theorem"
    );
    assert!(option.injectivity().is_some(), "option injectivity theorem");
    let binder = Variable::new(Name::global("payload"), Type::bool());
    let identity = Term::abstract_over(binder.clone(), Term::variable(binder));
    for (input, expected) in [
        (option.none(Type::bool()), truth.clone()),
        (option.some(falsity.clone())?, falsity.clone()),
    ] {
        let case = option.case(truth.clone(), identity.clone(), input)?;
        let derive = || {
            option
                .case_conv(&core, &case)?
                .ok_or_else(|| "expected an option case reduction".into())
        };
        let proof = derive()?;
        assert_eq!(equality(&proof)?, (&case, &expected));
        assert!(proof.hypotheses().is_empty());
        let checked = replay(&proof, &derive)?;
        assert_eq!(equality(&checked)?.1, &expected);
    }
    let unknown = Term::variable(Variable::new(
        Name::global("unknown_option"),
        option.option_type(Type::bool()),
    ));
    let case = option.case(truth.clone(), identity, unknown)?;
    assert!(option.case_conv(&core, &case)?.is_none());

    let checked = replay(&preservation, &prove)?;
    assert!(checked.hypotheses().is_empty());
    let (variables, _) = core.universal_rules().strip_forall(checked.conclusion());
    assert_eq!(variables, [&m, &l]);
    for (mentions, long) in [(true, true), (true, false), (false, true), (false, false)] {
        let (index, body) = theory.check_pair_selection(
            &preservation,
            boolean(&core, mentions)?,
            boolean(&core, long)?,
        )?;
        assert_eq!(index, if mentions && long { 0 } else { 1 });
        assert_eq!(body, boolean(&core, mentions && long)?);
        let input = pairs.mk_pair(boolean(&core, mentions)?, boolean(&core, long)?)?;
        let evaluated =
            program.evaluate(&core, &input, |guard| decide_boolean_guard(&core, guard))?;
        assert_eq!(evaluated.selected(), Some((index as usize, &body)));
    }
    let coverage = theory.prove_coverage(&preservation)?;
    assert!(coverage.hypotheses().is_empty());
    replay(&coverage, &|| {
        theory.prove_coverage(&theory.prove_pair_fallback(&program)?)
    })?;

    let check_guard = Term::variable(m);
    let changed_guard = Term::variable(l);
    let guard_eq = Term::equality(check_guard.clone(), changed_guard)?;
    let body_eq = Term::equality(check_guard, truth.clone())?;
    let congruence = || {
        theory.guarded_clause_congruence(
            &Theorem::assume(guard_eq.clone())?,
            &Theorem::assume(body_eq.clone())?,
        )
    };
    let law = congruence()?;
    assert_eq!(law.hypotheses().iter().collect::<Vec<_>>(), [&guard_eq]);
    replay(&law, &congruence)?;

    let empty = CaseProgram::new(&pairs, input_type.clone(), Type::bool(), vec![])?;
    let partial = CaseProgram::new(&pairs, input_type.clone(), Type::bool(), vec![first])?;
    let pair = pairs.mk_pair(truth.clone(), truth)?;
    let none = theory.denote(&empty, &pair)?;
    // A pair-typed free variable has no explicit constructor for HOL₂ to inspect.
    let stuck = Term::variable(Variable::new(Name::global("opaque_pair"), input_type));
    let miss = theory.denote(&partial, &stuck)?;
    let missed = theory.equate_by_computation(&miss, &none, &[])?;
    assert!(missed.hypotheses().is_empty());
    Ok(())
}
