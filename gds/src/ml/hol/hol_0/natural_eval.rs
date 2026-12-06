//! Proof-producing evaluation over the bundled OpenTheory natural-number laws.

use super::{
    app_beta_rhs_rule, bool::find_boolean_definition, equal::equation, CoreTheory, NaturalNumbers,
    NaturalNumerals, NaturalOp, NaturalOperations, RuleResult,
};
use crate::ml::hol::term_match::term_match;
use crate::ml::hol::{
    name::Name,
    object_thms::ObjectThms,
    rule,
    term::{Term, TermKind, Variable},
    theorem::Theorem,
};

/// Evaluate closed natural expressions and comparisons using imported theorems.
///
/// This implementation uses successor equations internally. The caller supplies a step
/// budget, and the converter bounds recursion depth independently of that budget.
pub struct NaturalEvaluation {
    natural: NaturalNumbers,
    numerals: NaturalNumerals,
    truth: Theorem,
    falsity: Term,
    laws: Vec<Theorem>,
}

impl NaturalEvaluation {
    /// Load the arithmetic and Boolean laws from the replayed OpenTheory exports (e.g. base).
    pub fn from_theorems(core: &CoreTheory, imports: &ObjectThms) -> RuleResult<Self> {
        let natural = NaturalNumbers::from_theorems(imports)?;
        let numerals = NaturalNumerals::from_theorems(imports)?;
        let operations = NaturalOperations::from_theorems(imports)?;
        let truth = core.truth().clone();
        let exports = || {
            imports
                .proofs()
                .filter_map(|(_, proof)| proof.data().theorem().ok())
                .filter(|theorem| theorem.hypotheses().is_empty())
        };
        let false_def = find_boolean_definition(exports(), "F")?;
        let not_def = find_boolean_definition(exports(), "~")?;
        let falsity = equation(&false_def)?.0.clone();
        let negation = equation(&not_def)?.0;
        let universal = core.universal_rules();
        let [pre, sub] =
            super::natural_laws::recover_arithmetic_laws(core, imports, &natural, &operations)?;
        let conjunction = core.conjunction_rules();
        let recovered = [
            conjunction.conjunct1(&pre)?,
            conjunction.conjunct1(&sub)?,
            conjunction.conjunct2(&sub)?,
        ];

        // Strip leading universal binders for matching, and retain the proof to specialize.
        let exported: Vec<_> = exports()
            .chain(&recovered)
            .map(|theorem| (theorem, universal.strip_forall(theorem.conclusion())))
            .collect();
        let lookup = |schema: &Term| -> RuleResult<Theorem> {
            for (theorem, (variables, body)) in &exported {
                let (Ok(to_schema), Ok(_)) = (term_match(body, schema), term_match(schema, body))
                else {
                    continue;
                };
                let mut instance = (*theorem).clone();
                let mut complete = true;
                for variable in variables {
                    let term = Term::variable((*variable).clone());
                    let Some(argument) = to_schema.apply(&term)? else {
                        // An identity substitution can leave a variable unchanged.
                        if schema.free_variables().contains(variable) {
                            instance = universal.spec(term, &instance)?;
                            continue;
                        }
                        complete = false;
                        break;
                    };
                    instance = universal.spec(argument, &instance)?;
                }
                if complete && instance.conclusion().alpha_eq(schema) {
                    return Ok(instance);
                }
            }
            Err("missing a required OpenTheory arithmetic law".into())
        };

        use NaturalOp::*;
        let zero = natural.zero().clone();
        let x = Term::variable(Variable::new(Name::global("hol0_x"), natural.ty().clone()));
        let y = Term::variable(Variable::new(Name::global("hol0_y"), natural.ty().clone()));
        let suc = |term: &Term| natural.mk_suc(term.clone());
        let sx = suc(&x)?;
        let sy = suc(&y)?;
        let unary = |op, x: &Term| operations.apply(op, &[x.clone()]);
        let binary = |op, x: &Term, y: &Term| operations.apply(op, &[x.clone(), y.clone()]);
        let bit = |b, x: &Term| Term::apply(numerals.bit_operator(b).clone(), x.clone());
        let not = |p: &Term| Term::apply(negation.clone(), p.clone());
        let equal = |x: &Term, y: &Term| Term::equality(x.clone(), y.clone());

        let mut laws = Vec::new();
        let mut equate = |left, right| -> RuleResult<()> {
            laws.push(lookup(&Term::equality(left, right)?)?);
            Ok(())
        };
        equate(bit(false, &zero)?, zero.clone())?;
        equate(bit(false, &sx)?, suc(&suc(&bit(false, &x)?)?)?)?;
        equate(bit(true, &x)?, suc(&bit(false, &x)?)?)?;
        equate(unary(Predecessor, &zero)?, zero.clone())?;
        equate(unary(Predecessor, &sx)?, x.clone())?;
        equate(binary(Add, &x, &zero)?, x.clone())?;
        equate(binary(Add, &x, &sy)?, suc(&binary(Add, &x, &y)?)?)?;
        equate(binary(Subtract, &x, &zero)?, x.clone())?;
        equate(
            binary(Subtract, &x, &sy)?,
            unary(Predecessor, &binary(Subtract, &x, &y)?)?,
        )?;
        equate(binary(Multiply, &x, &zero)?, zero.clone())?;
        equate(
            binary(Multiply, &x, &sy)?,
            binary(Add, &x, &binary(Multiply, &x, &y)?)?,
        )?;
        equate(binary(Power, &x, &zero)?, bit(true, &zero)?)?;
        equate(
            binary(Power, &x, &sy)?,
            binary(Multiply, &x, &binary(Power, &x, &y)?)?,
        )?;
        for op in [Even, Odd] {
            equate(unary(op, &sx)?, not(&unary(op, &x)?)?)?;
        }
        for op in [Lt, Le] {
            equate(binary(op, &sx, &sy)?, binary(op, &x, &y)?)?;
        }
        equate(binary(Le, &x, &zero)?, equal(&x, &zero)?)?;
        equate(binary(Gt, &x, &y)?, binary(Lt, &y, &x)?)?;
        equate(binary(Ge, &x, &y)?, binary(Le, &y, &x)?)?;
        equate(equal(&sx, &sy)?, equal(&x, &y)?)?;
        equate(not(truth.conclusion())?, falsity.clone())?;
        equate(not(&falsity)?, truth.conclusion().clone())?;

        for proposition in [
            unary(Even, &zero)?,
            binary(Lt, &zero, &sy)?,
            binary(Le, &zero, &y)?,
        ] {
            laws.push(Theorem::deduct_antisym(&lookup(&proposition)?, &truth)?);
        }
        for proposition in [
            unary(Odd, &zero)?,
            binary(Lt, &x, &zero)?,
            equal(&sx, &zero)?,
        ] {
            let negated = lookup(&not(&proposition)?)?;
            let implication =
                Theorem::eq_mp(&app_beta_rhs_rule(&not_def, proposition.clone())?, &negated)?;
            let forward = core
                .implication_rules()
                .mp(&implication, &Theorem::assume(proposition.clone())?)?;
            let arbitrary = Theorem::eq_mp(&false_def, &Theorem::assume(falsity.clone())?)?;
            let reverse = universal.spec(proposition, &arbitrary)?;
            laws.push(Theorem::deduct_antisym(&reverse, &forward)?);
        }

        let nonzero = laws.last().ok_or("missing successor nonzero law")?;
        let reversed_equality = Term::equality(zero, sx)?;
        let sym = rule::sym(&Theorem::assume(reversed_equality.clone())?)?;
        let false_from_sym = Theorem::eq_mp(nonzero, &sym)?;
        let arbitrary = Theorem::eq_mp(&false_def, &Theorem::assume(falsity.clone())?)?;
        let reverse = universal.spec(reversed_equality, &arbitrary)?;
        laws.push(Theorem::deduct_antisym(&reverse, &false_from_sym)?);

        Ok(Self {
            natural,
            numerals,
            truth,
            falsity,
            laws,
        })
    }

    /// Prove an equality with a canonical binary numeral or a Boolean truth value.
    pub fn eval(&self, term: &Term, max_steps: usize) -> RuleResult<Theorem> {
        let mut steps = max_steps;
        let proof = self.normalize(term, &mut steps, 0)?;
        let (_, value) = equation(&proof)?;
        if value.ty().is_bool() {
            return Ok(proof);
        }
        let count = self.count_successors(value)?;
        let numeral = self.numerals.mk_nat(count)?;
        let canonical = self.normalize(&numeral, &mut steps, 0)?;
        Ok(rule::trans(&proof, &rule::sym(&canonical)?)?)
    }

    fn normalize(&self, term: &Term, steps: &mut usize, depth: usize) -> RuleResult<Theorem> {
        if depth >= 256 || *steps == 0 {
            return Err("natural evaluation exceeded its proof budget".into());
        }
        *steps -= 1;
        let mut head = term;
        let mut operands = Vec::new();
        while let TermKind::Application(function, argument) = head.kind() {
            if operands.len() == 2 {
                return Err("too many operands in closed natural expression".into());
            }
            operands.push(argument);
            head = function;
        }
        if !matches!(head.kind(), TermKind::Constant(..)) {
            return Err("natural evaluation requires closed arithmetic syntax".into());
        }

        if operands.is_empty() {
            if term == self.natural.zero()
                || term == self.truth.conclusion()
                || term == &self.falsity
            {
                return Ok(Theorem::refl(term.clone())?);
            }
            return Err("unexpected constant in closed natural expression".into());
        }

        let mut proof = Theorem::refl(head.clone())?;
        for operand in operands.into_iter().rev() {
            proof = Theorem::app(&proof, &self.normalize(operand, steps, depth + 1)?)?;
        }
        let (_, applied) = equation(&proof)?;
        if self.natural.is_suc(applied) {
            return Ok(proof);
        }
        if let Some((left, right)) = applied.as_equality() {
            if left.ty() == self.natural.ty() && left == right {
                let same = Theorem::deduct_antisym(&Theorem::refl(left.clone())?, &self.truth)?;
                return Ok(rule::trans(&proof, &same)?);
            }
        }

        if let Some(rewrite) = self.rewrite(applied)? {
            let reduced = self.normalize(equation(&rewrite)?.1, steps, depth + 1)?;
            return Ok(rule::trans(&rule::trans(&proof, &rewrite)?, &reduced)?);
        }

        Err("no imported evaluation law for the natural expression".into())
    }

    fn rewrite(&self, term: &Term) -> RuleResult<Option<Theorem>> {
        for law in &self.laws {
            let (pattern, _) = equation(law)?;
            if let Ok(substitution) = term_match(pattern, term) {
                return Ok(Some(law.subst(&substitution)?));
            }
        }
        Ok(None)
    }

    fn count_successors(&self, mut term: &Term) -> RuleResult<u64> {
        let mut count = 0;
        while let Some(predecessor) = self.natural.dest_suc(term) {
            count += 1;
            term = predecessor;
        }
        if term != self.natural.zero() {
            return Err("expected a normalized natural number".into());
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::{
        article_version::ArticleVersion,
        interpretation::Interpretation,
        object_read, object_write,
        repository::Repository,
        theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
    };
    use std::path::Path;

    #[test]
    fn derives_and_replays_arithmetic_proofs_from_base() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories");
        let repo = Repository::open_source(path).unwrap();
        let mut graph = TheoryGraph::default();
        let spec = Specification {
            package: PackageId {
                name: "base".into(),
                version: vec![1, 221],
            },
            checksum: None,
            imports: Default::default(),
            interpretation: Interpretation::natural(),
        };
        let base = repo.import(&mut graph, &spec).unwrap();
        let imports = base.article().thms(&NativeTheoryBackend);
        let core = CoreTheory::from_theorems(imports).unwrap();
        let evaluation = NaturalEvaluation::from_theorems(&core, imports).unwrap();
        let operations = NaturalOperations::from_theorems(imports).unwrap();
        let numerals = NaturalNumerals::from_theorems(imports).unwrap();
        let n = |value| numerals.mk_nat(value).unwrap();
        let required = base.summary(&NativeTheoryBackend).requires;
        let cases = [
            (NaturalOp::Add, vec![n(2), n(3)], n(5)),
            (NaturalOp::Predecessor, vec![n(0)], n(0)),
            (NaturalOp::Subtract, vec![n(1), n(2)], n(0)),
            (NaturalOp::Subtract, vec![n(5), n(2)], n(3)),
        ];
        for (operation, operands, expected) in cases {
            let term = operations.apply(operation, &operands).unwrap();
            let proof = evaluation.eval(&term, 10_000).unwrap();
            assert_eq!(proof.conclusion().as_equality(), Some((&term, &expected)));
            assert!(proof.hypotheses().is_empty());
            assert!(proof.axioms().iter().all(|axiom| required.contains(axiom)));
            let article = object_write::derive_article(ArticleVersion::V6, imports, || {
                let core = CoreTheory::from_theorems(imports)?;
                NaturalEvaluation::from_theorems(&core, imports)?.eval(&term, 10_000)
            })
            .unwrap();
            let replayed = object_read::read_text(&article).unwrap();
            let replayed = &replayed.exports.get(proof.sequent()).unwrap().theorem;
            assert_eq!(replayed.axioms(), proof.axioms());
        }
    }
}
