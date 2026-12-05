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

## From simplification to proof search

`simp.ml` already does a limited kind of search. It selects candidate
equations, tries them, and looks for proofs of their conditions.
`tactics.ml` supplies the goal operations and combinators a proof search
can use to try alternatives and compose their justifications.

HOL₁ now has two more goal operations. [`DISCH_TAC`](../../../../ref/hol-light-ot/tactics.ml#L423)
adds the antecedent to a subgoal's assumptions. [`CONJ_TAC`](../../../../ref/hol-light-ot/tactics.ml#L521)
creates two subgoals with the same assumptions. The Rust refinements check
each supplied proof and use the corresponding inference to recover the
original conclusion.

The first explicit proof search study follows
[itab.ml](../../../../ref/hol-light-ot/itab.ml#L26).
`prove_imp_conj` closes goals by truth, known assumptions, or conjunction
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

## HOL₁ milestone check

The implemented path now reaches from typed rewriting and scoped
simplification to goal refinement and bounded proof search.

| Part | Rust interface | Worked proof |
| --- | --- | --- |
| Rewriting and simplification | [Conversions and RewriteIndex](hol_1.rs) | Rewrite under a lambda, discharge a local implication context, and orient commutativity. |
| Goal refinement | [Conversion and introduction tactics](hol_1/tactics.rs) | Use `simp_tac` with goal assumptions, or open a goal with `DISCH_TAC` and `CONJ_TAC`. |
| Propositional proof search | [prove_propositional](hol_1/tactics.rs) | Try both disjuncts, prove goals by cases, and use implications from the context. For example, derive `((p ⇒ r) ∧ (q ⇒ r)) ⇒ ((p ∨ q) ⇒ r)`. |

The search counts goal visits across alternatives and detects a goal
already being pursued. Its proofs export and replay through OpenTheory.
The earlier `prove_imp_conj` entry point uses the same search.

The full HL simplifier has richer indexing and configurable provers.
Its tactic engine tracks metavariables and instantiations, and its
first-order provers extend proof search beyond this propositional slice.
Those remain references for future work. The next planned milestone is
HOL₂'s study of typed cases and Plans.

The shared [theories](theories/) catalog supplies definitions and theorems
across the milestones. [Grand plan](SPECULATIVE-HOL-PLAN.md)
