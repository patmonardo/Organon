# HOL₂ Modules

[Official HOL module map](HOL_MODULES.md)

HOL₂ studies **typed cases, ordered Plans, and goal-directed tactics**. HOL₁ can match a typed
term and justify a rewrite. HOL₂ asks which clause of a case expression
applies, what it binds, and how those bindings and a guard determine the
result. Keep the source clauses visible so we can follow that decision
from its input to its result.

This is Logic-layer work aimed at conceptual validity. Empirical adequacy
comes from running the same examples through case evaluation and the
lowered Plan. Reflexive consistency requires the declared types, ordered
clauses, and reported branch to agree. Dialectical mediation keeps the
input, the bindings and guard, and the result visible in the derivation
of a decision.

## HOL Light source map

| Source in `ref/hol-light-ot` | What we take from it | Where it lands in Rust |
| --- | --- | --- |
| [`pair.ml`](../../../../ref/hol-light-ot/pair.ml#L42), `GEQ_DEF`, `_UNGUARDED_PATTERN`, `_GUARDED_PATTERN`, `_SEQPATTERN`, `_MATCH` | A guarded clause combines a pattern test, a guard, and a result relation. Sequential patterns consult the later clause when the earlier one has no result. | [Pattern](hol_2/pattern.rs) and [ordered case evaluation](hol_2/case_program.rs) express that behavior for the supported typed patterns. The Rust evaluator gives an explicit unmatched outcome and stops at the first successful clause. |
| [`pair.ml`](../../../../ref/hol-light-ot/pair.ml#L171), `is_pair`, `dest_pair`, `mk_pair` | Recognize and decompose an application of the pair constructor. | [`PairRules::dest_pair`](hol_0/pair.rs#L52) recognizes the shared OpenTheory constructor. HOL₂ recursively binds the two components of an explicit pair. |
| [`define.ml`](../../../../ref/hol-light-ot/define.ml#L123), `MATCH_SEQPATTERN` | This theorem expresses the choice between two sequential clauses as a conditional. | [`CaseProgram::prove_selection`](hol_2/case_program.rs) takes that proof direction for a closed input. Structural matching yields the remaining nested conditionals, then the proof reduces them to the chosen body. |
| [`class.ml`](../../../../ref/hol-light-ot/class.ml#L493), `COND_DEF`, `COND_TRUE`, `COND_FALSE` | The conditional and the exported laws for reducing it at truth and falsity. | [`ConditionalRules`](hol_1/conditional.rs) takes the conditional and both laws from the shared [`bool-class` theory](theories/bool-class/bool-class.thy) and applies them through [HOL₁ rewriting](hol_1/rewrite.rs). |
| [`bool.ml`](../../../../ref/hol-light-ot/bool.ml#L78), `TRUTH`, `AND_DEF`, `CONJ`, and [`F_DEF`](../../../../ref/hol-light-ot/bool.ml#L447) | The Boolean definitions and conjunction reasoning used by the guard fragment. | [`decide_boolean_guard`](hol_2/guard.rs) uses HOL₀'s imported definitions and derived rules to prove a closed guard equal to truth or falsity. |

HL's [`base.int`](../../../../ref/hol-light-ot/opentheory/base/base.int)
maps `HOLLight.COND`, `HOLLight.prod`, and `HOLLight.,` to the shared
OpenTheory vocabulary used by Rust. [`parser.ml`](../../../../ref/hol-light-ot/parser.ml#L503)
shows where HL surface cases become `_MATCH` and `_SEQPATTERN` terms.
The implemented slice starts with typed Rust clauses and proves the
residual conditional equation for a concrete input. The reading-list
rule and its Polars lowering are Organon code. [Worked example](../../../examples/dataset_bf_path_query.rs)

## Three forms of matching

| Form | Question | Result |
| --- | --- | --- |
| BaseFrame GQL | Which nodes and edges fit the Path? | Graph bindings keyed to the source data. |
| HOL₁ rewrite matching | Which substitution makes a theorem's left side fit this term? | An instantiated equality theorem when the rewrite is justified. |
| HOL₂ case matching | Which ordered clause accepts this typed value and its bindings? | The selected clause, its bindings, and its body result. |

The reading-list example computes Features from the BaseFrame bindings
and uses those Features as inputs to a case. Its MetaFrame Plan carries
forward the Path through `Plan::from_base`.
[Existing Plan handoff](../../collections/dataset/plan/component.rs)

## The first typed cases

Start with a variable, a wildcard, and a pair pattern. Use the product
type from the shared OpenTheory catalog and reuse HOL₀'s pair operations
and capture-avoiding substitution. A pattern binds typed values, a guard
reads those bindings, and a body produces the result. All clauses share
an input type and a result type. Start with distinct names within each
pattern and a Boolean guard over its bindings.

Read the clauses in order. A pattern miss advances to the next clause.
A match with a false guard also advances. A match with a true guard
selects the body and ends evaluation. Expose an unmatched result in the
core evaluator and use an explicit fallback in the reading-list example.
[HOL₀ pair rules](hol_0/pair.rs) · [Product theory](theories/pair-def/pair-def.thy)

The evaluator takes closed terms. Pair patterns recognize explicit
OpenTheory pair constructors, including nested pairs. The supplied
Boolean guard conversion handles truth, falsity, and conjunction. A
caller can supply another conversion that proves its guard equals truth
or falsity. For an input with a matching unconditional fallback,
`prove_selection` builds the residual HOL conditional expression and
proves its result. The test exports that theorem and replays it as an
OpenTheory article.
[Ordered case program](hol_2/case_program.rs)

## From a conversion to a tactic

[HL CONV_TAC](../../../../ref/hol-light-ot/tactics.ml#L341)
bridges a forward equality proof and a backward goal step. Our
[`conv_tac`](hol_2/tactics.rs) follows this step with a sequent as the goal context. Given
a goal `Γ ⊢ P` and a conversion yielding `Δ ⊢ P = Q`, it offers
`Γ ⊢ Q` as the subgoal. The justification uses equality modus ponens
with the symmetric equality to recover a proof of `P`. Both
`Δ` and the hypotheses of the supplied proof must be allowed by `Γ`.

A theorem of the goal can close it directly. A conversion to the imported
OpenTheory truth constant also closes the goal. The Rust result carries
zero or one subgoal and its justification. HL's general tactic machinery
also tracks metavariables, instantiation, and lists of subgoals.

## Sequencing goal refinements

`ConversionGoal::then_conversion` applies a second conversion to the
remaining subgoal. Given a goal `P` and justifications `Q = P` and
`R = Q`, transitivity gives `R = P`. A proof of `R` can then finish
the original goal. If a step closes the goal, its proof immediately
discharges the preceding subgoal. This is the single-subgoal slice of
[HOL Light's THEN](../../../../ref/hol-light-ot/tactics.ml#L133).

## From simplification to proof search

`simp.ml` already does a limited kind of search. It selects candidate
equations, tries them, and looks for proofs of their conditions.
`tactics.ml` supplies the goal operations and combinators a proof search
can use to try alternatives and compose their justifications.

HOL₂ has two introduction tactics. [`DISCH_TAC`](../../../../ref/hol-light-ot/tactics.ml#L423)
adds the antecedent to a subgoal's assumptions. [`CONJ_TAC`](../../../../ref/hol-light-ot/tactics.ml#L521)
creates two subgoals with the same assumptions. The Rust refinements check
each supplied proof and use the corresponding inference to recover the
original conclusion.

The first explicit proof search study follows
[itab.ml](../../../../ref/hol-light-ot/itab.ml#L26).
[`prove_propositional`](hol_2/tactics.rs) closes goals by truth, known assumptions, or conjunction
projections. It introduces implications and conjunctions recursively.
The step budget counts visited goals. A goal outside the supported
fragment can return without a proof, and budget exhaustion returns an error.

The first example proves `(p ∧ q) ⇒ (q ∧ p)` in four goal visits.
Discharge the implication, split the new conjunction goal, then prove
each conjunct from the original conjunction assumption. The proof exports
and replays through OpenTheory.

[meson.ml](../../../../ref/hol-light-ot/meson.ml#L853) and
[metis.ml](../../../../ref/hol-light-ot/metis.ml#L10386) are later examples
of first-order automation. Revisit their search and proof reconstruction
after the smaller tactic fragment is understood.

## Build order and checks

| Slice | Build | Completion check |
| --- | --- | --- |
| 1 · Typed patterns | Define the [pattern](hol_2/pattern.rs) and [case program](hol_2/case_program.rs) and check pattern types and binding scopes. | A pair pattern binds both components at their declared types. Ill-typed patterns and duplicate names in this fragment are rejected. |
| 2 · Ordered evaluation | Evaluate guards and select the first applicable clause. Return the selected clause, its bindings, and its result. | Work through a pattern miss, a false guard, two applicable clauses where the first wins, and an unmatched input. |
| 3 · HOL case laws | Use HOL₁ conversions and theorems to study individual case steps over imported pair and Boolean operations. | Prove and replay a concrete case equation, including the selected branch and the reason the preceding clause was passed over. |
| 4 · Plan lowering | Lower the worked case to operations on the reading-list Features, carrying the input Path and row keys. | Compare the case evaluator and lowered Plan on every candidate. Show the Feature values, clause, and action for each row. |

A concrete case equation tests the HOL representation of that case.
Agreement on fixture rows tests the lowering on those inputs. HOL₃
takes up the general theorem that lowering preserves first-match
evaluation for every input admitted by a stated schema.

## Reading-list Plan

The Path follows `REFERENCES` from `doc/0`. MetaFrame
computes `mentions_graph` and `long_enough`, then uses two clauses.

```text
(mentions_graph, long_enough) when mentions_graph and long_enough => Keep
_                                                                => Review
```

The guarded clause binds the candidate's Features. The fallback applies
to the remaining candidates. The example lowers this two-clause
program to a Polars conditional, compares both engines on all three
candidates, and replays the Path. It reports `Keep` for `doc/1` and
`Review` for `doc/2` and `doc/3`. The `MENTIONS` edge to `doc/4`
lies outside the query. [Worked example](../../../examples/dataset_bf_path_query.rs)

```sh
cargo run -p gds --example dataset_bf_path_query
```

HOL₂ uses the shared [theories](theories/) catalog and
[HOL₁ tools](HOL_1_MODULES.md). The [HOL₃ guide](HOL_3_MODULES.md)
picks up the H4 theory of ordered clauses, congruence, and coverage.
[Grand plan](SPECULATIVE-HOL-PLAN.md)
