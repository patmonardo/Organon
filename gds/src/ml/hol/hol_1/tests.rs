use super::{rewrite::rewrite_left, *};
use crate::ml::hol::{
    article_version::ArticleVersion,
    hol_0::{CoreTheory, PairRules},
    interpretation::Interpretation,
    name::Name,
    object_read, object_write,
    repository::Repository,
    term::{Term, Variable},
    theorem::Theorem,
    theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
    types::Type,
};
use std::path::Path;

#[test]
fn repeated_rewriting_orients_commutativity_and_replays() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories/bool-def/bool-def.art");
    let article = object_read::read_file(path).unwrap();
    let imports =
        super::super::object_thms::ObjectThms::from_exports(article.exports.values()).unwrap();
    let p = Term::variable(Variable::new(Name::global("p"), Type::bool()));
    let q = Term::variable(Variable::new(Name::global("q"), Type::bool()));
    let normalize = || -> ConvResult {
        let core = CoreTheory::from_bool_def(&article)?;
        let and = rewrite_left(core.conjunction_definition().conclusion())?;
        let pq = Term::apply_many(and.clone(), [p.clone(), q.clone()])?;
        let qp = Term::apply_many(and.clone(), [q.clone(), p.clone()])?;
        let conjunction = core.conjunction_rules();
        let swap = |term: Term| -> ConvResult {
            let assumed = Theorem::assume(term)?;
            conjunction.conj(
                &conjunction.conjunct2(&assumed)?,
                &conjunction.conjunct1(&assumed)?,
            )
        };
        let commutativity = Theorem::deduct_antisym(&swap(qp.clone())?, &swap(pq.clone())?)?;
        let (larger, smaller) = if pq.alpha_cmp(&qp).is_gt() {
            (&pq, &qp)
        } else {
            (&qp, &pq)
        };
        let rules = [commutativity.clone()];
        let index = RewriteIndex::new(&core, &rules)?;
        let one = index.rewrite(smaller, |_| Ok(None))?.unwrap();
        assert_eq!(one.conclusion().as_equality(), Some((smaller, larger)));
        let stable = index.simplify(smaller, &[], 0, 0)?;
        assert_eq!(stable.conclusion().as_equality(), Some((smaller, smaller)));

        let guard = Theorem::refl(core.truth().conclusion().clone())?;
        let conditional = core
            .implication_rules()
            .disch(guard.conclusion().clone(), &commutativity)?;
        let rules = [conditional, Theorem::deduct_antisym(&guard, core.truth())?];
        let conditional = RewriteIndex::new(&core, &rules)?;
        assert_eq!(
            conditional.simplify(smaller, &[], 1, 0)?.sequent(),
            stable.sequent()
        );
        let proof = index.simplify(larger, &[], 0, 1)?;
        assert_eq!(proof.conclusion().as_equality(), Some((larger, smaller)));
        assert!(proof.hypotheses().is_empty());
        Ok(proof)
    };
    let proof = normalize().unwrap();
    let article = object_write::derive_article(ArticleVersion::V6, &imports, normalize).unwrap();
    let replayed = object_read::read_text(&article).unwrap();
    assert_eq!(
        replayed.exports[proof.sequent()].theorem.axioms(),
        proof.axioms()
    );
}

#[test]
fn negated_equality_rewrites_in_both_directions_and_replays() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories/bool-def/bool-def.art");
    let article = object_read::read_file(path).unwrap();
    let imports =
        super::super::object_thms::ObjectThms::from_exports(article.exports.values()).unwrap();
    let p = Term::variable(Variable::new(Name::global("p"), Type::bool()));
    let q = Term::variable(Variable::new(Name::global("q"), Type::bool()));
    let original = Term::equality(p.clone(), q.clone()).unwrap();
    let swapped = Term::equality(q, p.clone()).unwrap();
    let rewrite = || -> ConvResult {
        let core = CoreTheory::from_bool_def(&article)?;
        let negation = rewrite_left(core.negation_definition().conclusion())?;
        let falsity = rewrite_left(core.falsity_definition().conclusion())?;
        let context = Term::apply(negation.clone(), original.clone())?;
        let index = RewriteIndex::new(&core, &[])?;
        let fact = Theorem::assume(context.clone())?;
        for target in [&original, &swapped] {
            let proof = index.simplify(target, std::slice::from_ref(&fact), 0, 1)?;
            assert_eq!(proof.conclusion().as_equality(), Some((target, falsity)));
            assert_eq!(proof.hypotheses(), std::slice::from_ref(&context));
        }
        let negated_p = Term::apply(negation.clone(), p.clone())?;
        let proof = index.simplify(&p, &[Theorem::assume(negated_p.clone())?], 0, 1)?;
        assert_eq!(proof.conclusion().as_equality(), Some((&p, falsity)));
        assert_eq!(proof.hypotheses(), &[negated_p]);

        let implies = rewrite_left(core.implication_definition().conclusion())?;
        let input = Term::apply_many(implies.clone(), [context.clone(), swapped.clone()])?;
        let expected = Term::apply_many(implies.clone(), [context, falsity.clone()])?;
        let proof = index.simplify(&input, &[], 0, 1)?;
        assert_eq!(proof.conclusion().as_equality(), Some((&input, &expected)));
        assert!(proof.hypotheses().is_empty());
        Ok(proof)
    };
    let proof = rewrite().unwrap();
    let recorded = object_write::derive_article(ArticleVersion::V6, &imports, rewrite).unwrap();
    let replayed = object_read::read_text(&recorded).unwrap();
    assert_eq!(
        replayed.exports[proof.sequent()].theorem.axioms(),
        proof.axioms()
    );
}

#[test]
fn simplification_rewrites_with_local_propositions_and_equations() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories/bool-def/bool-def.art");
    let article = object_read::read_file(path).unwrap();
    let imports =
        super::super::object_thms::ObjectThms::from_exports(article.exports.values()).unwrap();
    let p = Term::variable(Variable::new(Name::global("p"), Type::bool()));
    let q = Term::variable(Variable::new(Name::global("q"), Type::bool()));
    let equality = Term::equality(p.clone(), q.clone()).unwrap();
    let rewrite = || -> ConvResult {
        let core = CoreTheory::from_bool_def(&article)?;
        let (implies, _) = core
            .implication_definition()
            .conclusion()
            .as_equality()
            .unwrap();
        let implication = |left: &Term, right: &Term| {
            Term::apply_many(implies.clone(), [left.clone(), right.clone()])
        };
        let index = RewriteIndex::new(&core, &[])?;
        let input = implication(&p, &p)?;
        let expected = implication(&p, core.truth().conclusion())?;
        let proof = index.simplify(&input, &[], 0, 1)?;
        assert_eq!(proof.conclusion().as_equality(), Some((&input, &expected)));
        assert!(proof.hypotheses().is_empty());

        let input = implication(&equality, &p)?;
        let expected = implication(&equality, &q)?;
        let proof = index.simplify(&input, &[], 0, 1)?;
        assert_eq!(proof.conclusion().as_equality(), Some((&input, &expected)));
        assert!(proof.hypotheses().is_empty());
        let outside = index.simplify(&p, &[], 0, 0)?;
        assert_eq!(outside.conclusion().as_equality(), Some((&p, &p)));

        let r = Term::variable(Variable::new(Name::global("r"), Type::bool()));
        let (and, _) = core
            .conjunction_definition()
            .conclusion()
            .as_equality()
            .unwrap();
        let context = Term::apply_many(
            and.clone(),
            [p.clone(), Term::equality(q.clone(), r.clone())?],
        )?;
        let body = Term::apply_many(and.clone(), [p.clone(), q.clone()])?;
        let reduced = Term::apply_many(and.clone(), [core.truth().conclusion().clone(), r])?;
        let input = implication(&context, &body)?;
        let expected = implication(&context, &reduced)?;
        let direct = index.simplify(&body, &[Theorem::assume(context.clone())?], 0, 2)?;
        assert_eq!(direct.conclusion().as_equality(), Some((&body, &reduced)));
        assert_eq!(direct.hypotheses(), std::slice::from_ref(&context));
        let proof = index.simplify(&input, &[], 0, 2)?;
        assert_eq!(proof.conclusion().as_equality(), Some((&input, &expected)));
        assert!(proof.hypotheses().is_empty());
        Ok(proof)
    };
    let proof = rewrite().unwrap();
    let recorded = object_write::derive_article(ArticleVersion::V6, &imports, rewrite).unwrap();
    let replayed = object_read::read_text(&recorded).unwrap();
    assert_eq!(
        replayed.exports[proof.sequent()].theorem.axioms(),
        proof.axioms()
    );
}

#[test]
fn simplifier_proves_conditions_and_shares_the_rewrite_budget() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories/bool-def/bool-def.art");
    let article = object_read::read_file(path).unwrap();
    let imports =
        super::super::object_thms::ObjectThms::from_exports(article.exports.values()).unwrap();
    let x = Variable::new(Name::global("x"), Type::bool());
    let q = Term::variable(Variable::new(Name::global("q"), Type::bool()));
    let target = Term::apply(Term::abstract_over(x.clone(), Term::variable(x)), q.clone()).unwrap();
    let simplify = || -> ConvResult {
        let core = CoreTheory::from_bool_def(&article)?;
        let guard = Theorem::refl(core.truth().conclusion().clone())?;
        let beta = Theorem::beta_conv(target.clone())?;
        let conditional = core
            .implication_rules()
            .disch(guard.conclusion().clone(), &beta)?;
        let (implies, _) = core
            .implication_definition()
            .conclusion()
            .as_equality()
            .unwrap();
        let guarded = Term::apply_many(
            implies.clone(),
            [guard.conclusion().clone(), target.clone()],
        )?;
        let expected = Term::apply_many(implies.clone(), [guard.conclusion().clone(), q.clone()])?;
        let local_rules = [conditional.clone()];
        let local_index = RewriteIndex::new(&core, &local_rules)?;
        let proof = local_index.simplify(&guarded, &[], 1, 1)?;
        assert_eq!(
            proof.conclusion().as_equality(),
            Some((&guarded, &expected))
        );
        assert!(proof.hypotheses().is_empty());
        let outside = local_index.simplify(&target, &[], 1, 1)?;
        assert_eq!(outside.conclusion().as_equality(), Some((&target, &target)));
        let rules = [
            Theorem::refl(target.clone())?,
            conditional,
            Theorem::deduct_antisym(&guard, core.truth())?,
        ];
        let index = RewriteIndex::new(&core, &rules)?;
        let skipped = index.simplify(&target, &[], 0, 2)?;
        assert_eq!(skipped.conclusion().as_equality(), Some((&target, &target)));
        assert!(index.simplify(&target, &[], 1, 1).is_err());

        let fact = Theorem::assume(guard.conclusion().clone())?;
        let via_fact = index.simplify(&target, std::slice::from_ref(&fact), 1, 1)?;
        assert_eq!(via_fact.hypotheses(), fact.hypotheses());
        assert_eq!(via_fact.conclusion().as_equality(), Some((&target, &q)));
        let recursive = index.simplify(&target, &[], 1, 2)?;
        assert_eq!(recursive.conclusion().as_equality(), Some((&target, &q)));
        assert!(recursive.hypotheses().is_empty());
        Ok(proof)
    };
    let proof = simplify().unwrap();
    let recorded = object_write::derive_article(ArticleVersion::V6, &imports, simplify).unwrap();
    let replayed = object_read::read_text(&recorded).unwrap();
    assert_eq!(
        replayed.exports[proof.sequent()].theorem.axioms(),
        proof.axioms()
    );
}

#[test]
fn implication_conversion_discharges_local_context_and_replays() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories/bool-def/bool-def.art");
    let article = object_read::read_file(path).unwrap();
    let imports =
        super::super::object_thms::ObjectThms::from_exports(article.exports.values()).unwrap();
    let x = Variable::new(Name::global("x"), Type::bool());
    let identity = Term::abstract_over(x.clone(), Term::variable(x));
    let p = Term::variable(Variable::new(Name::global("p"), Type::bool()));
    let q = Term::variable(Variable::new(Name::global("q"), Type::bool()));
    let core = CoreTheory::from_bool_def(&article).unwrap();
    let (implies, _) = core
        .implication_definition()
        .conclusion()
        .as_equality()
        .unwrap();
    let antecedent = Term::apply(identity, p.clone()).unwrap();
    let input = Term::apply_many(implies.clone(), [antecedent, p.clone()]).unwrap();
    let expected = Term::apply_many(
        implies.clone(),
        [p.clone(), core.truth().conclusion().clone()],
    )
    .unwrap();
    let beta = |term: &Term| Ok(Theorem::beta_conv(term.clone())?);
    let rewrite = || -> ConvResult {
        let core = CoreTheory::from_bool_def(&article)?;
        imp_conv(
            &core,
            beta,
            |context, term| {
                assert_eq!(context.conclusion(), &p);
                assert_eq!(term, &p);
                Ok(Theorem::deduct_antisym(context, core.truth())?)
            },
            &input,
        )
    };
    let proof = rewrite().unwrap();
    assert_eq!(proof.conclusion().as_equality(), Some((&input, &expected)));
    assert!(proof.hypotheses().is_empty());
    let with_external = imp_conv(
        &core,
        beta,
        |context, _| {
            let local = Theorem::deduct_antisym(context, core.truth())?;
            core.implication_rules().add_asm(q.clone(), &local)
        },
        &input,
    )
    .unwrap();
    assert_eq!(with_external.hypotheses(), &[q]);
    let recorded = object_write::derive_article(ArticleVersion::V6, &imports, rewrite).unwrap();
    let replayed = object_read::read_text(&recorded).unwrap();
    assert_eq!(
        replayed.exports[proof.sequent()].theorem.axioms(),
        proof.axioms()
    );
}

#[test]
fn contextual_rewriting_uses_evidence_and_falls_through_on_a_missing_condition() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories/bool-def/bool-def.art");
    let article = object_read::read_file(path).unwrap();
    let imports =
        super::super::object_thms::ObjectThms::from_exports(article.exports.values()).unwrap();
    let x = Variable::new(Name::global("x"), Type::bool());
    let p = Variable::new(Name::global("p"), Type::bool());
    let identity = Term::abstract_over(x.clone(), Term::variable(x));
    let template = Term::apply(identity.clone(), Term::variable(p.clone())).unwrap();
    let q = Term::variable(Variable::new(Name::global("q"), Type::bool()));
    let target = Term::apply(identity, q.clone()).unwrap();

    let rewrite = || -> ConvResult {
        let core = CoreTheory::from_bool_def(&article)?;
        let beta = Theorem::beta_conv(template.clone())?;
        let conditional = core
            .implication_rules()
            .disch(Term::variable(p.clone()), &beta)?;
        let conditional = core.universal_rules().gen(p.clone(), &conditional)?;
        let fallback = Theorem::refl(target.clone())?;
        let rules = [conditional, fallback];

        let skipped = first_contextual_rewrite(&core, &rules, &target, |_| Ok(None))?.unwrap();
        assert_eq!(skipped.conclusion().as_equality(), Some((&target, &target)));
        assert!(first_contextual_rewrite(&core, &rules, &target, |_| {
            Ok(Some(Theorem::assume(Term::variable(p.clone()))?))
        })
        .is_err());

        let proof = first_contextual_rewrite(&core, &rules, &target, |condition| {
            assert_eq!(condition, &q);
            Ok(Some(Theorem::assume(condition.clone())?))
        })?
        .unwrap();
        let indexed = RewriteIndex::new(&core, &rules)?
            .rewrite(&target, |condition| {
                Ok(Some(Theorem::assume(condition.clone())?))
            })?
            .unwrap();
        assert_eq!(indexed.sequent(), proof.sequent());
        assert_eq!(proof.conclusion().as_equality(), Some((&target, &q)));
        assert_eq!(proof.hypotheses(), std::slice::from_ref(&q));

        let variable = Term::variable(p.clone());
        let conditional = core
            .implication_rules()
            .disch(variable.clone(), &Theorem::refl(variable)?)?;
        let conditional = core.universal_rules().gen(p.clone(), &conditional)?;
        let keyed_target = Term::equality(q.clone(), q.clone())?;
        let keyed_rule = Theorem::refl(keyed_target.clone())?;
        let rules = [conditional.clone(), keyed_rule.clone()];
        let index = RewriteIndex::new(&core, &rules)?;
        assert_eq!(index.candidate_counts(), (1, 1));
        let applied = index
            .rewrite(&keyed_target, |condition| {
                Ok(Some(Theorem::assume(condition.clone())?))
            })?
            .unwrap();
        assert_eq!(applied.hypotheses(), std::slice::from_ref(&keyed_target));

        let rules = [keyed_rule, conditional];
        let applied = RewriteIndex::new(&core, &rules)?
            .rewrite(&keyed_target, |_| {
                panic!("the earlier constant rule matches")
            })?
            .unwrap();
        assert!(applied.hypotheses().is_empty());
        Ok(proof)
    };
    let proof = rewrite().unwrap();
    let recorded = object_write::derive_article(ArticleVersion::V6, &imports, rewrite).unwrap();
    let replayed = object_read::read_text(&recorded).unwrap();
    assert!(replayed.exports[proof.sequent()]
        .theorem
        .axioms()
        .is_empty());
}

#[test]
fn conversion_order_and_budget_follow_the_selected_traversal() {
    let x = Variable::new(Name::global("x"), Type::bool());
    let target = Term::variable(Variable::new(Name::global("p"), Type::bool()));
    let identity = Term::abstract_over(x.clone(), Term::variable(x));
    let inner = Term::apply(identity.clone(), target.clone()).unwrap();
    let outer = Term::apply(identity, inner.clone()).unwrap();
    let beta = |term: &Term| -> OptionalConvResult {
        match Theorem::beta_conv(term.clone()) {
            Ok(proof) => Ok(Some(proof)),
            Err(super::super::theorem::InferenceError::ExpectedBetaRedex) => Ok(None),
            Err(error) => Err(error.into()),
        }
    };
    let once = once_depth_conv(beta, &outer).unwrap();
    assert_eq!(once.conclusion().as_equality(), Some((&outer, &inner)));
    let both = then_conv(
        |term| Ok(Theorem::beta_conv(term.clone())?),
        |term| Ok(Theorem::beta_conv(term.clone())?),
        &outer,
    )
    .unwrap();
    let deep = depth_conv(beta, &outer, 2).unwrap();
    assert_eq!(deep.conclusion().as_equality(), Some((&outer, &target)));
    assert_eq!(both.sequent(), deep.sequent());
    assert!(depth_conv(beta, &outer, 1).is_err());

    let siblings = Term::equality(inner.clone(), inner).unwrap();
    let expected = Term::equality(target.clone(), target.clone()).unwrap();
    let proof = once_depth_conv(beta, &siblings).unwrap();
    assert_eq!(
        proof.conclusion().as_equality(),
        Some((&siblings, &expected))
    );
    assert_eq!(
        depth_conv(beta, &target, 0).unwrap().sequent(),
        Theorem::refl(target).unwrap().sequent()
    );
}

#[test]
fn quantified_projection_rewrites_under_a_binder_and_replays() {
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
    let (x, y) = (
        Variable::new(Name::global("x"), Type::variable(Name::global("A"))),
        Variable::new(Name::global("y"), Type::variable(Name::global("B"))),
    );
    let a = Variable::new(Name::global("a"), Type::bool());
    let b = Term::variable(Variable::new(Name::global("b"), Type::bool()));
    let expected = Term::abstract_over(a.clone(), Term::variable(a.clone()));

    let conversion = || -> ConvResult {
        let core = CoreTheory::from_theorems(imports)?;
        let universal = core.universal_rules();
        let pairs = PairRules::from_theorems(universal, imports)?;
        let law = pairs
            .fst_pair(&pairs.mk_pair(Term::variable(x.clone()), Term::variable(y.clone()))?)?;
        let law = universal.gen(x.clone(), &universal.gen(y.clone(), &law)?)?;
        let input = Term::abstract_over(
            a.clone(),
            pairs.fst(pairs.mk_pair(Term::variable(a.clone()), b.clone())?)?,
        );
        let proof = abs_conv(|body| rewr_conv(universal, &law, body), &input)?;
        assert_eq!(proof.conclusion().as_equality(), Some((&input, &expected)));
        assert!(proof.hypotheses().is_empty());
        assert!(rewr_conv(universal, &law, &b).is_err());
        let (left, _) = proof.conclusion().as_equality().unwrap();
        let assumed = Theorem::assume(proof.conclusion().clone())?;
        assert_eq!(
            rewr_conv(universal, &assumed, left)?.hypotheses(),
            assumed.hypotheses()
        );
        let different = Term::abstract_over(
            a.clone(),
            pairs.fst(
                pairs.mk_pair(Term::variable(a.clone()), core.truth().conclusion().clone())?,
            )?,
        );
        assert!(rewr_conv(universal, &assumed, &different).is_err());
        let renamed = Variable::new(Name::global("renamed"), Type::bool());
        let alpha_target = Term::abstract_over(renamed.clone(), Term::variable(renamed));
        let reflexive = Theorem::refl(expected.clone())?;
        let alpha = rewr_conv(universal, &reflexive, &alpha_target)?;
        assert_eq!(
            alpha.conclusion().as_equality(),
            Some((&alpha_target, &expected))
        );

        Ok(proof)
    };

    let proof = conversion().unwrap();
    let article = object_write::derive_article(ArticleVersion::V6, imports, conversion).unwrap();
    let replayed = object_read::read_text(&article).unwrap();
    let theorem = &replayed.exports.get(proof.sequent()).unwrap().theorem;
    assert_eq!(theorem.axioms(), proof.axioms());
}
