//! Preservation, clause congruence, and concrete checks of a lowered case.

use crate::ml::hol::{
    hol_1::RewriteIndex,
    hol_2::{decide_boolean_guard, equality, CaseProgram, CaseResult, Pattern},
    hol_4::drule,
    rule,
    term::Term,
    theorem::Theorem,
};

use super::CaseTheory;

impl CaseTheory<'_> {
    /// For a guarded pair of bindings and a wildcard fallback, derive
    /// the universally quantified equation between the source and its lowering.
    pub fn prove_pair_fallback(&self, program: &CaseProgram<'_>) -> CaseResult<Theorem> {
        let [first, fallback] = program.clauses() else {
            return Err("expected two case clauses".into());
        };
        let Pattern::Pair(left, right) = &first.pattern else {
            return Err("expected a pair of bindings in the first clause".into());
        };
        let (Pattern::Bind(left), Pattern::Bind(right)) = (&**left, &**right) else {
            return Err("expected two named pair bindings".into());
        };
        if !matches!(fallback.pattern, Pattern::Wildcard(_)) || fallback.guard.is_some() {
            return Err("expected an unconditional wildcard fallback".into());
        }
        let guard = first
            .guard
            .as_ref()
            .ok_or("expected a guarded first clause")?;
        let input = self
            .pairs
            .mk_pair(Term::variable(left.clone()), Term::variable(right.clone()))?;
        let source = self.denote(program, &input)?;
        let lowered = self.conditionals.term(
            guard.clone(),
            self.indexed(0, first.body.clone())?,
            self.indexed(1, fallback.body.clone())?,
        )?;
        let target = self.option.some(lowered)?;
        let theorem = self.by_boolean_cases(guard, |assumed| {
            self.equate_by_computation(&source, &target, &[assumed])
        })?;
        let universal = self.core.universal_rules();
        universal.gen(left.clone(), &universal.gen(right.clone(), &theorem)?)
    }

    /// Rewrite a matched guarded clause. The body equality can assume the
    /// original guard equals truth. Both input equalities concern the binding
    /// supplied to the row, as in the matched portion of H4's row congruence.
    pub fn guarded_clause_congruence(
        &self,
        guards: &Theorem,
        bodies_on_success: &Theorem,
    ) -> CaseResult<Theorem> {
        let (guard, new_guard) = equality(guards)?;
        let (body, new_body) = equality(bodies_on_success)?;
        let none = self.option.none(body.ty().clone());
        let original =
            self.conditionals
                .term(guard.clone(), self.option.some(body.clone())?, none.clone())?;
        let rewritten =
            self.conditionals
                .term(new_guard.clone(), self.option.some(new_body.clone())?, none)?;
        self.by_boolean_cases(guard, |assumed| {
            let rewritten_guard = rule::trans(&rule::sym(guards)?, &assumed)?;
            let original_step = self.conditionals.reduce(self.core, &original, &assumed)?;
            let rewritten_step =
                self.conditionals
                    .reduce(self.core, &rewritten, &rewritten_guard)?;
            let middle = if equality(&assumed)?.1 == self.core.truth().conclusion() {
                rule::rand(
                    self.option.some_operator(body.ty().clone()),
                    bodies_on_success,
                )?
            } else {
                Theorem::refl(self.option.none(body.ty().clone()))?
            };
            Ok(rule::trans(
                &rule::trans(&original_step, &middle)?,
                &rule::sym(&rewritten_step)?,
            )?)
        })
    }

    /// Specialize the preservation theorem and compute its two sides.
    /// Returns the selected clause index and the body result.
    pub fn check_pair_selection(
        &self,
        theorem: &Theorem,
        left: Term,
        right: Term,
    ) -> CaseResult<(u64, Term)> {
        let universal = self.core.universal_rules();
        let at_input = universal.spec(right, &universal.spec(left, theorem)?)?;
        let (source, target) = equality(&at_input)?;
        if !at_input.hypotheses().is_empty() {
            return Err("expected a preservation theorem without hypotheses".into());
        }
        let lowered = self.selection_payload(target)?;
        let (_, arguments) = lowered.strip_applications();
        let [guard, _, _] = arguments.as_slice() else {
            return Err("expected a lowered conditional".into());
        };
        let guard_value = decide_boolean_guard(self.core, guard)?;
        let index = RewriteIndex::new(self.core, &self.computations)?;
        let computed = index.simplify(target, std::slice::from_ref(&guard_value), 0, 128)?;
        let result = equality(&computed)?.1;
        let choice = self.selection_payload(result)?;
        let (clause, body) = self
            .pairs
            .dest_pair(choice)
            .ok_or("expected index and body")?;
        self.equate_by_computation(source, result, std::slice::from_ref(&guard_value))?;
        Ok((
            self.numerals
                .dest_nat(clause)
                .ok_or("expected a clause numeral")?,
            body.clone(),
        ))
    }

    pub(super) fn equate_by_computation(
        &self,
        left: &Term,
        right: &Term,
        facts: &[Theorem],
    ) -> CaseResult<Theorem> {
        let index = RewriteIndex::new(self.core, &self.computations)?;
        let left = index.simplify(left, facts, 0, 128)?;
        let right = index.simplify(right, facts, 0, 128)?;
        Ok(rule::trans(&left, &rule::sym(&right)?)?)
    }

    fn by_boolean_cases(
        &self,
        guard: &Term,
        mut branch: impl FnMut(Theorem) -> CaseResult<Theorem>,
    ) -> CaseResult<Theorem> {
        let universal = self.core.universal_rules();
        let split = universal.spec(guard.clone(), &self.boolean_cases)?;
        let (_, yes, no) = split
            .conclusion()
            .as_binary_application()
            .ok_or("expected Boolean cases disjunction")?;
        let when_true = branch(Theorem::assume(yes.clone())?)?;
        let when_false = branch(Theorem::assume(no.clone())?)?;
        drule::disj_cases(self.core, &split, &when_true, &when_false)
    }
}
