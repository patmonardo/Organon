# HOL₃ Modules

[Official HOL module map](HOL_MODULES.md)

HOL₃ asks **why a lowered Plan makes the same decision as its source
clauses for every admitted input**. HOL₂ already runs the reading-list
case, proves individual case equations, and checks three candidate rows
against the MetaFrame Plan. HOL₃ makes the ordered case itself an object
we can reason about in HOL. [HOL₂ guide](HOL_2_MODULES.md)

This is Logic-layer work aimed at conceptual validity. Empirical adequacy
comes from checking the modeled decision against the running Plan.
Reflexive consistency requires the theorem and the Plan to use the same
binding order, guard, and action encoding. Dialectical mediation keeps the
Path, the bound Features, and the chosen clause visible as evidence for
the decision. [Alignment charter](../../../../docs/ALIGNMENT-CHARTER-STATISTICAL-REFLECTION.md)

## Source map

H4's `src/pattern_matches` is the main reference for HOL₃. Its
[README](/home/pat/GitHub/HOL/src/pattern_matches/README) explains why it
represents ordered clauses inside the logic and derives theorems about
their transformations. HOL₃ takes the following pieces for the
reading-list case.

| Source | What to read | What HOL₃ takes from it |
| --- | --- | --- |
| [H4 `patternMatchesScript.sml`](/home/pat/GitHub/HOL/src/pattern_matches/patternMatchesScript.sml:99) | `PMATCH_ROW_COND`, `PMATCH_ROW`, and `PMATCH` | A binding must satisfy both the pattern and the guard. Make each clause return an optional result and take the first success. An empty Organon case returns `None`; H4's whole `PMATCH` instead uses `PMATCH_INCOMPLETE` when its rows are exhausted. |
| [H4 `patternMatchesScript.sml`](/home/pat/GitHub/HOL/src/pattern_matches/patternMatchesScript.sml:217) | `PMATCH_ROW_EQ_NONE`, `PMATCH_ROW_EQ_SOME`, and `PMATCH_EVAL` | Derive how miss and success determine whether evaluation falls through or selects the body. Use these equations to connect the source clauses to the lowered conditional. |
| [H4 `patternMatchesScript.sml`](/home/pat/GitHub/HOL/src/pattern_matches/patternMatchesScript.sml:156) | `PMATCH_ROW_CONG` and `PMATCH_CONG` | Compare guards on successful bindings and compare bodies where those guards hold. Carry the row equation into the ordered case. |
| [H4 `patternMatchesScript.sml`](/home/pat/GitHub/HOL/src/pattern_matches/patternMatchesScript.sml:1002) | `PMATCH_IS_EXHAUSTIVE_def` and `PMATCH_IS_EXHAUSTIVE_REWRITES` | Express coverage as the existence of a successful clause and prove it for the wildcard fallback. |
| [H4 `patternMatchesSyntax.sig`](/home/pat/GitHub/HOL/src/pattern_matches/patternMatchesSyntax.sig:10) | `mk_PMATCH_ROW`, `dest_PMATCH_ROW`, and `mk_PMATCH_ROW_PABS` | Study the term interface for building and inspecting a row and its binders. Start from the checked [HOL₂ clause representation](hol_2/case_program.rs). |
| [HL `define.ml`](../../../../ref/hol-light-ot/define.ml#L123) and [`class.ml`](../../../../ref/hol-light-ot/class.ml#L501) | `MATCH_SEQPATTERN`, `COND_TRUE`, and `COND_FALSE` | Continue the HOL₂ bridge from ordered choice to conditionals. Use the shared OpenTheory conditional laws when proving the behavior of the target expression. |

The preservation theorem relates two Organon terms. One denotes
the two HOL₂ clauses. The other models the conditional built by the
example's `lower_review` and records the index of the clause represented
by each arm. The running Plan emits the action label.
[Worked Plan](../../../examples/dataset_bf_path_query.rs)

## The first theorem

Take the pair `(mentions_graph, long_enough)` handed to the case by the
MetaFrame Plan. Each component is a present Boolean value. The first
clause binds both Features and keeps the document when their conjunction
holds. The wildcard clause reviews every candidate that reaches it.

Use `(clause index, action)` as the result of a successful match. Indices
start at zero. The existing example encodes `Keep` as true and `Review`
as false before rendering the action text. In the following study
notation, `source` and `lowered` stand for the two HOL denotations.

```text
∀ m l : bool.
  source (m, l) = Some (lowered (m, l))

lowered (m, l) =
  if m ∧ l then (0, Keep) else (1, Review)
```

The implementation builds `source` by composing ordered clauses with the
OpenTheory option eliminator. Each clause yields `Some` when its pattern
and guard succeed and `None` otherwise. The ordered case takes the first
`Some`. The proof splits on the guard, applies the option and conditional
computation laws, and generalizes over both Features. The lowered result
is a witness for the separate coverage theorem.
Different clause indices make a priority error visible even when two
clauses produce the same action.
[Case denotation](hol_3/case_theory.rs) · [Lowering proof](hol_3/lowering.rs) · [Coverage](hol_3/coverage.rs) · [HOL₂ case program](hol_2/case_program.rs) · [Worked Plan](../../../examples/dataset_bf_path_query.rs)

## Build order and checks

| Slice | Build | Completion check |
| --- | --- | --- |
| 1 · Case denotation | Represent success and failure with the shared OpenTheory option type. Start with typed bindings, wildcard, explicit pair construction, and a Boolean guard. Define ordered choice over a clause and its remaining clauses. | Derive the equations for pattern miss, false guard, and first success. An empty case yields `None`. Check that a successful earlier clause takes precedence over an applicable later one. |
| 2 · Coverage and congruence | Prove coverage for the reading-list wildcard fallback. Derive a clause congruence law whose hypotheses follow execution: compare guards on successful bindings and bodies where the guard holds. | The coverage proof works for arbitrary Boolean Feature pairs. A rewrite of a guard or body under the stated hypotheses preserves the clause result. |
| 3 · Lowering theorem | Derive the quantified equation using imported Boolean, pair, and option laws and HOL₁ conversions. Export the proof with the shared OpenTheory writer. | Replay the article in Rust. Check the quantified conclusion and required axioms. Specialize the theorem at all four Boolean input pairs and inspect the clause and action. |
| 4 · Running Plan | Exercise the same four pairs against the reading-list lowering and keep the original query run as the Path example. Relate each Feature binding to its column and the Boolean action to its rendered label. | Cover the previously unexercised `(false, false)` combination in the lowering check. The original run still shows the candidate keys, Feature values, actions, and replayed Path. |

Use the shared [OpenTheory catalog](theories/) and its
[option](theories/option/option.thy), [pair](theories/pair/pair.thy),
and [Boolean conditional](theories/bool-class/bool-class.thy) theories.
Reuse the [HOL₁ rewriting tools](HOL_1_MODULES.md) and the
[article writer](object_write.rs) and [reader](object_read.rs).

## Path, Plan, and theorem

BaseFrame identifies the referenced documents and carries their keys
with the Path. MetaFrame evaluates the Plan over the two Features. The
proposed LogicFrame role is to relate that execution evidence to the HOL
theorem by recording which bindings and action encoding instantiate it.

The first theorem is about the decision over two Boolean Features.
Connecting it to a run requires present Boolean columns, the indicated
Feature-to-column mapping, and agreement between the HOL conditional
and the lowered expression on those values. The current example exposes
the action column and the HOL₂ clause trace. Its two distinct action
labels let us check the branch correspondence on the fixture. Text
processing, null handling, and the GQL traversal have their own
semantics and fall outside the first theorem's statement.
[Worked Plan](../../../examples/dataset_bf_path_query.rs)

HOL₃ ends with an article that Rust produces and checks. HOL₄ takes that
worked slice into two-way exchange with H4. [Grand plan](SPECULATIVE-HOL-PLAN.md)

Run the example to replay the article, specialize the theorem on all four
Boolean Feature pairs, and compare with the lowered Plan. An optional path
saves the checked OpenTheory article.

```sh
cargo run -p gds --example dataset_bf_path_query -- /tmp/reading-list.art
```
