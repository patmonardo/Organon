# HOL₂ Modules

HOL₂ studies **typed cases and ordered Plans**. HOL₁ can match a typed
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
| [`pair.ml`](../../../../ref/hol-light-ot/pair.ml#L42), `GEQ_DEF`, `_UNGUARDED_PATTERN`, `_GUARDED_PATTERN`, `_SEQPATTERN`, `_MATCH` | A guarded clause combines a pattern test, a guard, and a result relation. Sequential patterns consult the later clause when the earlier one has no result. | [`Pattern`, `Clause`, and `CaseProgram::evaluate`](hol_2.rs) express that behavior for the supported typed patterns. The Rust evaluator gives an explicit unmatched outcome and stops at the first successful clause. |
| [`pair.ml`](../../../../ref/hol-light-ot/pair.ml#L171), `is_pair`, `dest_pair`, `mk_pair` | Recognize and decompose an application of the pair constructor. | [`PairRules::dest_pair`](hol_0/pair.rs#L52) recognizes the shared OpenTheory constructor. HOL₂ recursively binds the two components of an explicit pair. |
| [`define.ml`](../../../../ref/hol-light-ot/define.ml#L123), `MATCH_SEQPATTERN` | This theorem expresses the choice between two sequential clauses as a conditional. | [`CaseProgram::prove_selection`](hol_2.rs#L206) takes that proof direction for a closed input. Structural matching yields the remaining nested conditionals, then the proof reduces them to the chosen body. |
| [`class.ml`](../../../../ref/hol-light-ot/class.ml#L493), `COND_DEF`, `COND_TRUE`, `COND_FALSE` | The conditional and the exported laws for reducing it at truth and falsity. | [`ConditionalRules`](hol_2.rs#L276) takes the conditional and both laws from the shared [`bool-class` theory](theories/bool-class/bool-class.thy) and applies them through [HOL₁ rewriting](hol_1.rs#L30). |
| [`bool.ml`](../../../../ref/hol-light-ot/bool.ml#L78), `TRUTH`, `AND_DEF`, `CONJ`, and [`F_DEF`](../../../../ref/hol-light-ot/bool.ml#L447) | The Boolean definitions and conjunction reasoning used by the guard fragment. | [`decide_boolean_guard`](hol_2.rs#L403) uses HOL₀'s imported definitions and derived rules to prove a closed guard equal to truth or falsity. |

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
[HOL₂ implementation](hol_2.rs)

## Build order and checks

| Slice | Build | Completion check |
| --- | --- | --- |
| 1 · Typed patterns | Define the small case representation in `hol_2.rs` and check pattern types and binding scopes. | A pair pattern binds both components at their declared types. Ill-typed patterns and duplicate names in this fragment are rejected. |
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
