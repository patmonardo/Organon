# HOL₁ Modules

[Official HOL module map](HOL_MODULES.md)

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
[HOL₀ implication rules](hol_0/bool.rs)

## HOL Light source map

| Source | Study | Rust starting point |
| --- | --- | --- |
| [fusion.ml](../../../../ref/hol-light-ot/fusion.ml) | The core term, theorem, and inference interface underlying derived proof tools. | [Term](term.rs), [Theorem](theorem.rs), and [rule](rule.rs). |
| [equal.ml](../../../../ref/hol-light-ot/equal.ml) | Conversions for applications and abstractions, conversion composition, and traversal order. | [HOL₀ conversions](hol_0/equal.rs) already derive beta and equality substitution. |
| [drule.ml](../../../../ref/hol-light-ot/drule.ml) | `PART_MATCH` specializes quantified theorems and matches a selected part of their conclusion. | [Theorem matching](hol_1/theorem_match.rs) combines checked specialization, [term matching](term_match.rs), and theorem substitution. Rewriting and [Drule](hol_4/drule.rs) share it. |
| [simp.ml](../../../../ref/hol-light-ot/simp.ml) | `REWR_CONV` uses `PART_MATCH lhs`. Its later rewriting and simplification functions organize collections of rewrite rules. | The first HOL₁ slice is one theorem-directed rewrite. |
| [nets.ml](../../../../ref/hol-light-ot/nets.ml) | Discrimination nets index candidate rules for larger rewrite collections. | Study after the single-rule behavior is established. |
| [tactics.ml](../../../../ref/hol-light-ot/tactics.ml) | Tactics turn goals into subgoals and justification functions. `CONV_TAC` connects a conversion to a goal. | [HOL₂ tactics](hol_2/tactics.rs) consume the conversion result. |
| [itab.ml](../../../../ref/hol-light-ot/itab.ml) | The intuitionistic prover used in the surrounding HL development. | [HOL₂ propositional search](hol_2/tactics.rs) is the bounded Rust slice. |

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
variables and checks binders and types. [The rewrite conversion](hol_1/rewrite.rs) specializes quantifiers, keeps hypothesis variables fixed,
and checks that instantiation preserves the hypotheses. Matching supplies a
substitution. The instantiated theorem supplies the proof. HL's higher-order
matching and its abstraction conversion's fresh-binder retry remain further
study.

## Conversion composition and traversal

[Conversion composition](hol_1/conversion.rs) follows `THENC` with `then_conv`. The second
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

## Handoff to a proof goal

A conversion yields a checked equality between terms. [HOL₂ tactics](HOL_2_MODULES.md#from-a-conversion-to-a-tactic)
use that equality to refine a goal and retain the justification for
reconstructing it from the resulting subgoals.

## Conditional equations and context

HOL Light's `IMP_REWR_CONV` matches the left side of the equation in
`P ⇒ l = r`. Its simplifier then tries to establish the instantiated
condition. HOL₁'s `try_conditional_rewr_conv` asks the caller for a
theorem of that condition and applies modus ponens to obtain the
rewrite equality. The resulting theorem carries the hypotheses and
axiom dependencies of both proofs.
[HOL Light conditional rewrites](../../../../ref/hol-light-ot/simp.ml#L19)

`first_contextual_rewrite` tries ordinary and conditional equations
in the caller's order. If a condition has no proof, the next rule can
be tried. A supplied proof of a different proposition is an error.
The caller chooses how to find condition proofs. In the proposed
Frame example, this could mean looking up an admitted typed Feature
and supplying a theorem under the recorded input assumptions.

## Indexing rewrite rules

`RewriteIndex` groups equations and conditional equations by the
constant at the head of the left side. A lookup includes general
patterns, such as a variable or an abstraction, and tries all candidates
in the caller's order. The matcher and condition prover still determine
whether a candidate applies. The result is the same kind of equality
theorem used by the unindexed conversion.

HOL Light uses a more detailed discrimination net. The first Rust index
uses only head constants, a distinction that the current structural
matcher can rule out before inspecting the rest of a term.
[HL rule insertion](../../../../ref/hol-light-ot/simp.ml#L91) ·
[HL nets](../../../../ref/hol-light-ot/nets.ml)

## Simplifying an implication in context

HOL Light registers a congruence theorem for implication. Given
`p = p'`, it simplifies the consequent under a local assumption of
`p'`. From `p' ⊢ q = q'` it can then prove
`⊢ (p ⇒ q) = (p' ⇒ q')`. The assumption `p'` belongs to the
consequent conversion and is discharged in proving the overall equality.
[HOL Light's implication congruence](../../../../ref/hol-light-ot/theorems.ml#L406)

HOL₁'s `imp_conv` follows that structure using the existing Rust
implication rules. For example, beta conversion rewrites
`(λx. x) p` to `p`, and the assumption of `p` lets the consequent
conversion rewrite `p` to `T`. The result is
`⊢ (((λx. x) p) ⇒ p) = (p ⇒ T)`. It can be exported and replayed
through OpenTheory. The caller chooses the two conversions.

## Proving rewrite conditions by simplification

`RewriteIndex::simplify` uses the same rule collection to simplify the
target and to prove conditions. It first looks for the condition among
supplied theorems or the imported truth theorem. It can then simplify the
condition and use a theorem of the simplified proposition to recover a
proof of the original condition. This follows the structure of HOL Light's
[basic_prover](../../../../ref/hol-light-ot/simp.ml#L232).

Condition depth bounds nested proof attempts. The rewrite budget is shared
by the target and its conditions, and reflexive rewrites are skipped.
The test uses `T = T` as a condition. Simplifying that proposition to
`T` supplies the proof needed for the outer rewrite. The result exports
as an OpenTheory article.

## Local context during simplification

When the indexed simplifier reaches an implication, it simplifies the
antecedent first. It then supplies the rewritten antecedent as a fact
while simplifying the consequent. Implication congruence discharges
that local assumption before the simplifier returns to the surrounding
term. This follows the context augmentation in HOL Light's
[RUN_SUB_CONV](../../../../ref/hol-light-ot/simp.ml#L291).

With only the rule `(T = T) ⇒ ((λx. x) q) = q` available, the
simplifier can rewrite `(λx. x) q` inside the consequent of
`(T = T) ⇒ ((λx. x) q)`. The same expression by itself has no
condition proof in that rule set. The test checks both cases and
replays the proof of the complete implication.

## Context facts as rewrite rules

HOL Light's `AUGMENT_SIMPSET` also turns context theorems into rewrite
rules. HOL₁ now tries context facts after the configured rules. An
equation can rewrite its left side. A fact proving `P` can rewrite
the proposition `P` to `T`, using deduction antisymmetry and the
imported truth theorem.
[HOL Light rewrite maker](../../../../ref/hol-light-ot/simp.ml#L138) ·
[Context augmentation](../../../../ref/hol-light-ot/simp.ml#L269)

This gives `⊢ (p ⇒ p) = (p ⇒ T)` using only the local fact `p`.
With the local equation `p = q`, it also proves
`⊢ ((p = q) ⇒ p) = ((p = q) ⇒ q)`. Both use implication congruence
to discharge the local fact. HOL₁ also projects both conjuncts of a
context theorem, recursively for nested conjunctions. The projections
retain the original proof dependencies. For example, the local
assumption `p ∧ (q = r)` supplies a proof of `p` and an equation for
`q`, so the consequent `p ∧ q` simplifies to `T ∧ r`.
A fact proving `¬P` now supplies `P = F` using the OpenTheory
definitions of negation and falsity. A negated equality supplies
both orientations. For example, from `¬(p = q)`, the simplifier can
rewrite both `p = q` and `q = p` to `F`. These rewrites retain
the fact's hypotheses. [HOL Light EQF_INTRO](../../../../ref/hol-light-ot/bool.ml#L478)

## Ordered rewriting

HOL Light detects permutative equations by matching each side against
the other. During repeated simplification, it uses an ordering to
choose an orientation. HOL₁ follows that design with the existing
Rust alpha-aware term order. A rewrite such as conjunction commutativity
fires only when the instantiated right side is smaller. Conditional
rules check orientation before asking for a proof of the condition.
[HOL Light rule orientation](../../../../ref/hol-light-ot/simp.ml#L27)

Single-step rewriting still uses the direction supplied by the theorem.
Repeated simplification retains a shared step budget. HOL Light uses a
different term order designed for associativity and commutativity.

## HOL₁ milestone check

The implemented slice covers proof-producing term rewrites and bounded
contextual simplification. Its tests rewrite under a lambda, use a
local implication context, and orient commutativity. [Conversions](hol_1/conversion.rs) ·
[RewriteIndex](hol_1/rewrite.rs) · [Simplification](hol_1/simplify.rs)

The full HL simplifier has richer indexing and configurable provers.
[HOL₂](HOL_2_MODULES.md#from-a-conversion-to-a-tactic) uses the conversion
results in goal refinement and bounded proof search.

The shared [theories](theories/) catalog supplies definitions and theorems
across the milestones. [Grand plan](SPECULATIVE-HOL-PLAN.md)
