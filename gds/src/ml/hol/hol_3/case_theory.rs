//! Logical denotation of ordered cases and imports for the case theory.
//!
//! H4's PMATCH motivates the optional result of a clause and ordered choice.

use crate::ml::hol::{
    hol_0::{boolean, CoreTheory, NaturalNumerals, OptionDatatype, PairRules},
    hol_1::conditional::ConditionalRules,
    hol_2::{equality, instantiate, CaseProgram, CaseResult},
    object_thms::ObjectThms,
    term::Term,
    theorem::Theorem,
};

/// OpenTheory constants and computation rules used in a case denotation.
pub struct CaseTheory<'a> {
    pub(super) core: &'a CoreTheory,
    pub(super) pairs: &'a PairRules,
    pub(super) conditionals: ConditionalRules,
    pub(super) numerals: NaturalNumerals,
    pub(super) option: OptionDatatype,
    pub(super) computations: Vec<Theorem>,
    pub(super) boolean_cases: Theorem,
}

impl<'a> CaseTheory<'a> {
    pub fn from_theorems(
        core: &'a CoreTheory,
        pairs: &'a PairRules,
        imports: &ObjectThms,
    ) -> CaseResult<Self> {
        let option = OptionDatatype::from_theorems(core, imports)?;
        let conditionals = ConditionalRules::from_theorems(core, imports)?;
        let mut computations = Vec::from(conditionals.computation_laws());
        computations.extend_from_slice(option.case_equations());
        let universal = core.universal_rules();
        let mut boolean_cases = None;
        let disjunction = equality(core.disjunction_definition())?.0;
        let truth = boolean(core, true)?;
        let falsity = boolean(core, false)?;
        for (_, proof) in imports.proofs() {
            let theorem = proof.data().theorem()?;
            if !theorem.hypotheses().is_empty() {
                continue;
            }
            let (variables, body) = universal.strip_forall(theorem.conclusion());
            if let [value] = variables.as_slice() {
                if value.ty.is_bool() {
                    let term = Term::variable((*value).clone());
                    let expected = Term::apply_many(
                        disjunction.clone(),
                        [
                            Term::equality(term.clone(), truth.clone())?,
                            Term::equality(term, falsity.clone())?,
                        ],
                    )?;
                    if body == &expected {
                        boolean_cases = Some(theorem.clone());
                    }
                }
            }
        }
        Ok(Self {
            core,
            pairs,
            conditionals,
            numerals: NaturalNumerals::from_theorems(imports)?,
            option,
            computations,
            boolean_cases: boolean_cases.ok_or("missing OpenTheory Boolean cases theorem")?,
        })
    }

    pub(super) fn indexed(&self, index: usize, body: Term) -> CaseResult<Term> {
        Ok(self
            .pairs
            .mk_pair(self.numerals.mk_nat(index.try_into()?)?, body)?)
    }

    /// Denote the ordered clauses at a typed input as an OpenTheory term.
    ///
    /// As in HOL₂, pair patterns inspect explicit pair constructors. Their
    /// components may be symbolic, so the resulting term can be quantified.
    pub fn denote(&self, program: &CaseProgram<'_>, input: &Term) -> CaseResult<Term> {
        if input.ty() != &program.input {
            return Err("expected a case input of the declared type".into());
        }
        let payload = self.pairs.product_type(
            self.numerals.mk_nat(0)?.ty().clone(),
            program.result.clone(),
        );
        let none = self.option.none(payload.clone());
        let mut tail = none.clone();
        for (index, clause) in program.clauses().iter().enumerate().rev() {
            let mut bindings = Vec::new();
            let row = if clause.pattern.bind(self.pairs, input, &mut bindings) {
                let body = equality(&instantiate(&clause.body, &bindings)?)?.1.clone();
                let success = self.option.some(self.indexed(index, body)?)?;
                match &clause.guard {
                    Some(guard) => {
                        let guard = equality(&instantiate(guard, &bindings)?)?.1.clone();
                        self.conditionals.term(guard, success, none.clone())?
                    }
                    None => success,
                }
            } else {
                none.clone()
            };
            tail = self
                .option
                .case(tail, self.option.some_operator(payload.clone()), row)?;
        }
        Ok(tail)
    }

    pub(super) fn selection_payload<'t>(&self, term: &'t Term) -> CaseResult<&'t Term> {
        self.option
            .dest_some(term)
            .ok_or_else(|| "expected a successful case result".into())
    }
}
