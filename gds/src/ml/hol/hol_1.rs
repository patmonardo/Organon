//! Proof-producing term conversions studied from HOL Light.

use std::{collections::BTreeSet, error::Error};

use super::{
    hol_0::{alpha_link_conv, CoreTheory, UniversalRules},
    name::Name,
    rule,
    sequent::Sequent,
    term::{Term, TermKind, Variable},
    term_match::term_match_with_fixed,
    theorem::Theorem,
};

type ConvResult = Result<Theorem, Box<dyn Error + Send + Sync>>;
type OptionalConvResult = Result<Option<Theorem>, Box<dyn Error + Send + Sync>>;
type GoalResult = Result<ConversionGoal, Box<dyn Error + Send + Sync>>;

/// Specialize and match an equality theorem's left side against the target.
///
/// This is the structural matching slice of HOL Light's REWR_CONV. Free
/// variables shared with hypotheses are fixed and instantiation must preserve
/// the hypotheses. The theorem's left side uses the target's exact spelling.
pub fn rewr_conv(universal: &UniversalRules, theorem: &Theorem, target: &Term) -> ConvResult {
    try_rewr_conv(universal, theorem, target)?
        .ok_or_else(|| "rewrite does not match the term".into())
}

/// Try a rewrite while distinguishing a miss from a malformed rewrite.
pub fn try_rewr_conv(
    universal: &UniversalRules,
    theorem: &Theorem,
    target: &Term,
) -> OptionalConvResult {
    let mut names: BTreeSet<_> = theorem
        .hypotheses()
        .iter()
        .chain([theorem.conclusion(), target])
        .flat_map(Term::free_variables)
        .map(|variable| variable.name)
        .collect();
    let mut fresh_names = (0..).map(|index| Name::global(format!("rewr_{index}")));
    let mut specialized = theorem.clone();
    while let Some((binder, _)) = universal.dest_forall(specialized.conclusion()) {
        let name = fresh_names
            .find(|name| names.insert(name.clone()))
            .expect("fresh variable names");
        let variable = Term::variable(Variable::new(name, binder.ty.clone()));
        specialized = universal.spec(variable, &specialized)?;
    }

    let (left, _) = specialized
        .conclusion()
        .as_equality()
        .ok_or("expected a rewrite equality")?;
    let fixed = specialized
        .hypotheses()
        .iter()
        .flat_map(Term::free_variables)
        .collect();
    let Ok(substitution) = term_match_with_fixed(left, target, &fixed) else {
        return Ok(None);
    };
    let result = specialized.subst(&substitution)?;
    if result.hypotheses() != specialized.hypotheses() {
        return Ok(None);
    }

    Ok(Some(align_conversion(result, target)?))
}

/// Compose two successful conversions by transitivity, as in THENC.
pub fn then_conv(
    first: impl FnOnce(&Term) -> ConvResult,
    second: impl FnOnce(&Term) -> ConvResult,
    term: &Term,
) -> ConvResult {
    let first = align_conversion(first(term)?, term)?;
    let (_, middle) = first
        .conclusion()
        .as_equality()
        .ok_or("expected an equality")?;
    let second = align_conversion(second(middle)?, middle)?;
    Ok(rule::trans(&first, &second)?)
}

/// Try rewrite theorems in caller order, stopping at the first match.
pub fn first_rewrite(
    universal: &UniversalRules,
    theorems: &[Theorem],
    term: &Term,
) -> OptionalConvResult {
    for theorem in theorems {
        if let Some(proof) = try_rewr_conv(universal, theorem, term)? {
            return Ok(Some(proof));
        }
    }
    Ok(None)
}

/// Try the root first, descending on a miss. Both application children can
/// contribute a rewrite, as in HOL Light's ONCE_DEPTH_CONV.
pub fn once_depth_conv(convert: impl Fn(&Term) -> OptionalConvResult, term: &Term) -> ConvResult {
    match once_depth(&convert, term)? {
        Some(proof) => Ok(proof),
        None => Ok(Theorem::refl(term.clone())?),
    }
}

fn once_depth(convert: &impl Fn(&Term) -> OptionalConvResult, term: &Term) -> OptionalConvResult {
    if let Some(proof) = convert(term)? {
        return Ok(Some(align_conversion(proof, term)?));
    }
    convert_children(term, |child| once_depth(convert, child))
}

/// Rewrite children first, then repeat at the root of each visited term.
/// The budget counts successful rewrites across the traversal.
pub fn depth_conv(
    convert: impl Fn(&Term) -> OptionalConvResult,
    term: &Term,
    mut steps: usize,
) -> ConvResult {
    let proof = depth(&convert, term, &mut steps)?;
    match proof {
        Some(proof) => Ok(proof),
        None => Ok(Theorem::refl(term.clone())?),
    }
}

fn depth(
    convert: &impl Fn(&Term) -> OptionalConvResult,
    term: &Term,
    steps: &mut usize,
) -> OptionalConvResult {
    let mut proof = convert_children(term, |child| depth(convert, child, steps))?;
    loop {
        let current = match &proof {
            Some(theorem) => {
                theorem
                    .conclusion()
                    .as_equality()
                    .ok_or("expected an equality")?
                    .1
            }
            None => term,
        };
        let Some(next) = convert(current)? else {
            return Ok(proof);
        };
        *steps = steps
            .checked_sub(1)
            .ok_or("rewrite step budget exhausted")?;
        let next = align_conversion(next, current)?;
        proof = Some(match proof {
            Some(previous) => rule::trans(&previous, &next)?,
            None => next,
        });
    }
}

fn convert_children(
    term: &Term,
    mut convert: impl FnMut(&Term) -> OptionalConvResult,
) -> OptionalConvResult {
    match term.kind() {
        TermKind::Application(function, argument) => {
            let left = convert(function)?;
            let right = convert(argument)?;
            match (left, right) {
                (Some(left), Some(right)) => Ok(Some(Theorem::app(&left, &right)?)),
                (Some(left), None) => Ok(Some(rule::rator(&left, argument.clone())?)),
                (None, Some(right)) => Ok(Some(rule::rand(function.clone(), &right)?)),
                (None, None) => Ok(None),
            }
        }
        TermKind::Abstraction(binder, body) => match convert(body)? {
            Some(proof) => Ok(Some(Theorem::abs(binder.clone(), &proof)?)),
            None => Ok(None),
        },
        _ => Ok(None),
    }
}

/// Apply a conversion to the function in an application.
pub fn rator_conv(convert: impl FnOnce(&Term) -> ConvResult, term: &Term) -> ConvResult {
    let TermKind::Application(function, argument) = term.kind() else {
        return Err("expected an application".into());
    };
    let proof = align_conversion(convert(function)?, function)?;
    Ok(rule::rator(&proof, argument.clone())?)
}

/// Apply a conversion to the argument in an application.
pub fn rand_conv(convert: impl FnOnce(&Term) -> ConvResult, term: &Term) -> ConvResult {
    let TermKind::Application(function, argument) = term.kind() else {
        return Err("expected an application".into());
    };
    let proof = align_conversion(convert(argument)?, argument)?;
    Ok(rule::rand(function.clone(), &proof)?)
}

/// Apply a conversion under a binder using kernel abstraction.
pub fn abs_conv(convert: impl FnOnce(&Term) -> ConvResult, term: &Term) -> ConvResult {
    let TermKind::Abstraction(binder, body) = term.kind() else {
        return Err("expected an abstraction".into());
    };
    let proof = align_conversion(convert(body)?, body)?;
    Ok(Theorem::abs(binder.clone(), &proof)?)
}

fn align_conversion(proof: Theorem, term: &Term) -> ConvResult {
    let (left, _) = proof
        .conclusion()
        .as_equality()
        .ok_or("expected a conversion equality")?;
    if left == term {
        return Ok(proof);
    }
    Ok(rule::trans(
        &alpha_link_conv(left.clone(), term.clone())?,
        &proof,
    )?)
}

/// The result of applying a conversion to a goal.
pub struct ConversionGoal {
    subgoal: Option<Sequent>,
    justification: Theorem,
}

impl ConversionGoal {
    pub fn subgoal(&self) -> Option<&Sequent> {
        self.subgoal.as_ref()
    }

    /// Apply a conversion tactic to the remaining subgoal and compose its justification.
    pub fn then_conversion(
        self,
        core: &CoreTheory,
        convert: impl FnOnce(&Term) -> ConvResult,
    ) -> GoalResult {
        let Some(goal) = &self.subgoal else {
            return Ok(self);
        };
        let next = conv_tac(core, convert, goal)?;
        let justification = if next.subgoal.is_some() {
            rule::trans(&next.justification, &self.justification)?
        } else {
            self.finish(Some(&next.justification))?
        };
        Ok(Self {
            subgoal: next.subgoal,
            justification,
        })
    }

    /// Supply a proof of the remaining subgoal or retrieve a closed goal's proof.
    pub fn finish(self, proof: Option<&Theorem>) -> ConvResult {
        match (self.subgoal, proof) {
            (None, None) => Ok(self.justification),
            (Some(goal), Some(proof)) => {
                if !proof.conclusion().alpha_eq(goal.conclusion()) {
                    return Err("proof does not establish the conversion subgoal".into());
                }
                check_goal_hypotheses(&goal, proof)?;
                Ok(Theorem::eq_mp(&self.justification, proof)?)
            }
            _ => Err("expected one proof for an open subgoal or none for a closed goal".into()),
        }
    }
}

/// Refine a goal through the equality produced by a conversion, as in CONV_TAC.
/// This slice uses a sequent context and supports at most one subgoal.
pub fn conv_tac(
    core: &CoreTheory,
    convert: impl FnOnce(&Term) -> ConvResult,
    goal: &Sequent,
) -> GoalResult {
    let target = goal.conclusion();
    let proof = convert(target)?;
    check_goal_hypotheses(goal, &proof)?;
    if proof.conclusion().alpha_eq(target) {
        let sequent = Sequent::new(proof.hypotheses().iter().cloned(), target.clone())?;
        return Ok(ConversionGoal {
            subgoal: None,
            justification: rule::alpha(&sequent, &proof)?,
        });
    }

    let equality = align_conversion(proof, target)?;
    let (_, right) = equality
        .conclusion()
        .as_equality()
        .ok_or("expected a conversion equality")?;
    let reverse = rule::sym(&equality)?;
    if right == core.truth().conclusion() {
        return Ok(ConversionGoal {
            subgoal: None,
            justification: Theorem::eq_mp(&reverse, core.truth())?,
        });
    }
    Ok(ConversionGoal {
        subgoal: Some(Sequent::new(
            goal.hypotheses().iter().cloned(),
            right.clone(),
        )?),
        justification: reverse,
    })
}

fn check_goal_hypotheses(
    goal: &Sequent,
    proof: &Theorem,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    for hypothesis in proof.hypotheses() {
        if goal
            .hypotheses()
            .binary_search_by(|allowed| allowed.alpha_cmp(hypothesis))
            .is_err()
        {
            return Err("proof uses a hypothesis outside the goal context".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::{
        article_version::ArticleVersion,
        hol_0::PairRules,
        interpretation::Interpretation,
        object_read, object_write,
        repository::Repository,
        theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
        types::Type,
    };
    use std::path::Path;

    #[test]
    fn conversion_tactic_refines_a_goal_and_checks_its_justification() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories/bool-def/bool-def.art");
        let article = object_read::read_file(path).unwrap();
        let imports =
            super::super::object_thms::ObjectThms::from_exports(article.exports.values()).unwrap();
        let x = Variable::new(Name::global("x"), Type::bool());
        let identity = Term::abstract_over(x.clone(), Term::variable(x));
        let p = Term::variable(Variable::new(Name::global("p"), Type::bool()));
        let q = Term::variable(Variable::new(Name::global("q"), Type::bool()));
        let target = Term::apply(identity.clone(), p.clone()).unwrap();
        let goal = Sequent::new([p.clone()], target).unwrap();
        let beta = |term: &Term| Ok(Theorem::beta_conv(term.clone())?);
        let core = CoreTheory::from_bool_def(&article).unwrap();
        let step = conv_tac(&core, beta, &goal).unwrap();
        assert_eq!(step.subgoal().unwrap().conclusion(), &p);
        assert!(step
            .finish(Some(&Theorem::assume(q.clone()).unwrap()))
            .is_err());
        let foreign = rule::prove_hyp(
            &Theorem::assume(q.clone()).unwrap(),
            &Theorem::axiom(Sequent::new([q], p.clone()).unwrap()),
        )
        .unwrap();
        assert!(conv_tac(&core, beta, &goal)
            .unwrap()
            .finish(Some(&foreign))
            .is_err());

        let recorded = object_write::derive_article(ArticleVersion::V6, &imports, || {
            let core = CoreTheory::from_bool_def(&article)?;
            let premise = Theorem::assume(p.clone())?;
            conv_tac(&core, beta, &goal)?.finish(Some(&premise))
        })
        .unwrap();
        let replayed = object_read::read_text(&recorded).unwrap();
        assert!(replayed
            .exports
            .get(&goal)
            .unwrap()
            .theorem
            .axioms()
            .is_empty());

        let nested = Term::apply(identity.clone(), goal.conclusion().clone()).unwrap();
        let nested_goal = Sequent::new([p.clone()], nested).unwrap();
        let refined = conv_tac(&core, beta, &nested_goal)
            .unwrap()
            .then_conversion(&core, beta)
            .unwrap();
        assert_eq!(refined.subgoal().unwrap().conclusion(), &p);
        let recorded = object_write::derive_article(ArticleVersion::V6, &imports, || {
            let core = CoreTheory::from_bool_def(&article)?;
            let premise = Theorem::assume(p.clone())?;
            conv_tac(&core, beta, &nested_goal)?
                .then_conversion(&core, beta)?
                .finish(Some(&premise))
        })
        .unwrap();
        let replayed = object_read::read_text(&recorded).unwrap();
        assert!(replayed
            .exports
            .get(&nested_goal)
            .unwrap()
            .theorem
            .axioms()
            .is_empty());

        let truth = core.truth().conclusion().clone();
        let inner = Term::apply(identity.clone(), truth).unwrap();
        let goal = Sequent::new([], Term::apply(identity, inner).unwrap()).unwrap();
        let closed = conv_tac(&core, beta, &goal)
            .unwrap()
            .then_conversion(&core, beta)
            .unwrap()
            .then_conversion(&core, |_| panic!("closed goal has no subgoal to convert"))
            .unwrap();
        assert!(closed.subgoal().is_none());
        assert_eq!(closed.finish(None).unwrap().sequent(), &goal);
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
        let article =
            object_write::derive_article(ArticleVersion::V6, imports, conversion).unwrap();
        let replayed = object_read::read_text(&article).unwrap();
        let theorem = &replayed.exports.get(proof.sequent()).unwrap().theorem;
        assert_eq!(theorem.axioms(), proof.axioms());
    }
}
