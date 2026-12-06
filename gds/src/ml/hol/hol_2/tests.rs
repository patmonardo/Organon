use super::*;
use crate::ml::hol::{
    article_version::ArticleVersion,
    interpretation::Interpretation,
    object_read, object_write,
    repository::Repository,
    theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
};
use crate::ml::hol::{
    hol_0::{CoreTheory, PairRules},
    name::Name,
    term::{Term, Variable},
    theorem::Theorem,
    types::Type,
};
use std::path::Path;

#[test]
fn ordered_pattern_cases_check_types_select_first_and_replay_proofs() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories");
    let repository = Repository::open_source(path).unwrap();
    let spec = Specification {
        package: PackageId {
            name: "base".into(),
            version: vec![1, 221],
        },
        checksum: None,
        imports: Default::default(),
        interpretation: Interpretation::natural(),
    };
    let base = repository
        .import(&mut TheoryGraph::default(), &spec)
        .unwrap();
    let imports = base.article().thms(&NativeTheoryBackend);
    let run = || -> CaseResult<Theorem> {
        let core = CoreTheory::from_theorems(imports)?;
        let pairs = PairRules::from_theorems(core.universal_rules(), imports)?;
        let conditionals = ConditionalRules::from_theorems(&core, imports)?;
        let truth = boolean(&core, true)?;
        let falsity = boolean(&core, false)?;
        let input_type = pairs.product_type(Type::bool(), Type::bool());
        let x = Variable::new(Name::global("x"), Type::bool());
        let y = Variable::new(Name::global("y"), Type::bool());
        let pattern = Pattern::pair(Pattern::Bind(x.clone()), Pattern::Bind(y.clone()));
        let first = Clause {
            pattern,
            guard: Some(Term::variable(x.clone())),
            body: Term::variable(y.clone()),
        };
        let fallback = Clause {
            pattern: Pattern::Wildcard(input_type.clone()),
            guard: None,
            body: truth.clone(),
        };
        let program = CaseProgram::new(
            &pairs,
            input_type.clone(),
            Type::bool(),
            vec![first.clone(), fallback.clone()],
        )?;
        let choose = |guard: &Term| decide_boolean_guard(&core, guard);
        let both = pairs.mk_pair(truth.clone(), falsity.clone())?;
        let one = program.evaluate(&core, &both, choose)?;
        assert_eq!(one.selected(), Some((0, &falsity)));
        assert!(
            matches!(&one.outcomes[0], ClauseOutcome::Selected { bindings, .. }
                if bindings == &[(x.clone(), truth.clone()), (y.clone(), falsity.clone())])
        );

        let rejected = pairs.mk_pair(falsity.clone(), falsity.clone())?;
        let result = program.evaluate(&core, &rejected, choose)?;
        assert!(matches!(
            result.outcomes[0],
            ClauseOutcome::GuardFalse { .. }
        ));
        assert_eq!(result.selected(), Some((1, &truth)));
        let proof = program.prove_selection(&core, &conditionals, &rejected, choose)?;
        assert_eq!(equality(&proof)?.1, &truth);
        assert!(proof.hypotheses().is_empty());
        let earlier = program.prove_selection(&core, &conditionals, &both, choose)?;
        assert_eq!(equality(&earlier)?.1, &falsity);

        let v = Variable::new(Name::global("identity"), input_type.clone());
        let stuck = Term::apply(
            Term::abstract_over(v.clone(), Term::variable(v)),
            rejected.clone(),
        )?;
        let missed = program.evaluate(&core, &stuck, choose)?;
        assert!(matches!(missed.outcomes[0], ClauseOutcome::PatternMiss));
        let partial = CaseProgram::new(
            &pairs,
            input_type.clone(),
            Type::bool(),
            vec![first.clone()],
        )?;
        assert!(partial
            .evaluate(&core, &rejected, choose)?
            .selected()
            .is_none());
        assert!(program.evaluate(&core, &truth, choose).is_err());

        let duplicate = Clause {
            pattern: Pattern::pair(Pattern::Bind(x.clone()), Pattern::Bind(x)),
            ..first
        };
        assert!(
            CaseProgram::new(&pairs, input_type.clone(), Type::bool(), vec![duplicate]).is_err()
        );
        let wrong_body = Clause {
            body: rejected,
            ..fallback
        };
        assert!(CaseProgram::new(&pairs, input_type, Type::bool(), vec![wrong_body]).is_err());
        Ok(proof)
    };
    let proof = run().unwrap();
    let text = object_write::derive_article(ArticleVersion::V6, imports, run).unwrap();
    let replayed = object_read::read_text(&text).unwrap();
    assert_eq!(
        replayed.exports[proof.sequent()].theorem.axioms(),
        proof.axioms()
    );
}
