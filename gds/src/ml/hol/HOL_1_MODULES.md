# HOL₁ Modules

HOL₁ studies proof-producing rewriting in the HOL Light OpenTheory source.
The target is a Rust interface for matching and transforming HOL terms while
retaining a theorem for each transformation.

This is Logic-layer work aimed at conceptual validity. Empirical adequacy asks
for runnable examples and proof replay. Reflexive consistency keeps the source
term, result, hypotheses, and axiom dependencies inspectable. Dialectical
mediation keeps the original and transformed expressions connected by the
proved equality.

## Reading a conversion

A conversion takes a term and returns an equality theorem. Given the
OpenTheory projection law

```text
⊢ ∀x y. fst (x, y) = x
```

a rewrite of `fst (a, b)` yields `⊢ fst (a, b) = a`. The theorem carries
the evidence that permits the replacement. A conversion can also fail when
the term has no matching form.

A derivation is a particular sequence or tree of justified inference steps.
A derivation system supplies the rules for constructing such steps. Open
Logic calls natural deduction a derivation system, and presents assumption
discharge as one of its characteristic operations. HOL₀ already derives
implication introduction with `disch`. [Open Logic natural deduction](../../../../reality/src/logos/open-logic/content/first-order-logic/proof-systems/natural-deduction.tex) ·
[HOL₀ implication rules](hol_0.rs)

## HOL Light source map

| Source | Study | Rust starting point |
| --- | --- | --- |
| [fusion.ml](../../../../ref/hol-light-ot/fusion.ml) | The core term, theorem, and inference interface underlying derived proof tools. | [Term](term.rs), [Theorem](theorem.rs), and [rule](rule.rs). |
| [equal.ml](../../../../ref/hol-light-ot/equal.ml) | Conversions for applications and abstractions, conversion composition, and traversal order. | [HOL₀ conversions](hol_0.rs) already derive beta and equality substitution. |
| [drule.ml](../../../../ref/hol-light-ot/drule.ml) | `PART_MATCH` specializes quantified theorems and matches a selected part of their conclusion. | [term_match](term_match.rs), [UniversalRules](hol_0.rs), and theorem substitution. |
| [simp.ml](../../../../ref/hol-light-ot/simp.ml) | `REWR_CONV` uses `PART_MATCH lhs`. Its later rewriting and simplification functions organize collections of rewrite rules. | The first HOL₁ slice is one theorem-directed rewrite. |
| [nets.ml](../../../../ref/hol-light-ot/nets.ml) | Discrimination nets index candidate rules for larger rewrite collections. | Study after the single-rule behavior is established. |
| [tactics.ml](../../../../ref/hol-light-ot/tactics.ml) | Tactics turn goals into subgoals and justification functions. `CONV_TAC` connects a conversion to a goal. | Study after conversions and their proof recording. |
| [itab.ml](../../../../ref/hol-light-ot/itab.ml) | The intuitionistic prover used in the surrounding HL development. | A later study of proof search and its relationship to checked inference. |

## Reading the repository

[hol.ml](../../../../ref/hol-light-ot/hol.ml) shows the load order. Begin
with `equal.ml`, `drule.ml`, and `simp.ml` for the path from equality
rules to rewriting. Read `tactics.ml` next for the path from a rewrite to a
goal and its justification.

The [OpenTheory loader](../../../../ref/hol-light-ot/opentheory/load.ml)
and its [export code](../../../../ref/hol-light-ot/opentheory/src/export.ml)
show where HL's proof construction meets article interchange.
Read `pair.ml`, `nums.ml`, and `arith.ml` alongside individual examples.
The shared catalog already supplies laws from these areas. The parser,
printer, and larger mathematics developments can be read as their
operations become relevant to our examples.

## First slice: theorem-directed rewriting

1. Accept an equality theorem with optional leading universal quantifiers.
2. Specialize quantified variables, match the left side against a target, and
   instantiate types and terms.
3. Return a theorem whose left side is the submitted target, including its
   spelling where alpha-equivalent binders differ.
4. Preserve the proof's hypotheses and axiom dependencies. HOL Light's
   `PART_MATCH` treats free variables shared with hypotheses as fixed and
   rejects a match that changes the hypotheses.
5. Exercise a non-match, repeated variables, incompatible types, alpha
   equivalence, capture avoidance, and rules with assumptions.
6. Record the result as an OpenTheory article and replay the proof. Test
   `fst (a, b)` using the imported pair projection theorem.

The existing matcher is a useful starting point. It matches free pattern
variables and checks binders and types. [HOL₁](hol_1.rs) specializes quantifiers, keeps hypothesis variables fixed,
and checks that instantiation preserves the hypotheses. Matching supplies a
substitution. The instantiated theorem supplies the proof. HL's higher-order
matching and its abstraction conversion's fresh-binder retry remain further
study.

## Conversion composition and traversal

[HOL₁](hol_1.rs) now follows `THENC` with `then_conv`. The second
conversion takes the first theorem's right side, and transitivity joins
the two proofs. `first_rewrite` tries theorems in caller order.

- **`once_depth_conv`** tries the root and descends on a miss. Each child
  of an application can contribute a rewrite in the same traversal.
- **`depth_conv`** visits the children first and repeats at the root of
  each visited term. A caller-supplied budget counts successful rewrite
  steps across the traversal.
- **`try_rewr_conv`** represents a miss with `Ok(None)`. Traversal
  propagates proof errors, including failed abstraction. HOL Light's
  conversion combinators use exceptions to signal conversion failure.

For `(λx. x) ((λx. x) p)`, the root-first traversal leaves
`(λx. x) p`. The bottom-up traversal reaches `p` in two beta steps.
Both results are equality theorems. [HL conversion composition and traversal](../../../../ref/hol-light-ot/equal.ml)

## From a conversion to a tactic

[HOL Light's CONV_TAC](../../../../ref/hol-light-ot/tactics.ml#L341)
bridges a forward equality proof and a backward goal step. Our
`conv_tac` follows this step with a sequent as the goal context. Given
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

For the proposed Frame integration, BaseFrame supplies typed Path bindings.
MetaFrame can use conversions when transforming expressions for Features.
LogicFrame can check the equations that justify those transformations.
The correspondence to a graph operation in GraphFrame belongs with the
theory of that operation.

## Subsequent slices

- **Rule collections** — study how HL indexes candidate equations and how
  simplification uses premises and contexts.
- **Tactic composition** — study multi-subgoal composition and the instantiations HL passes
  back to its justifications.
- **Proof search** — study HL's automation as a way to find derivations and
  retain the resulting OpenTheory proof.

The shared [theories](theories/) catalog supplies definitions and theorems
for examples across the milestones. [Grand plan](SPECULATIVE-HOL-PLAN.md)
