# HOL₄ Modules

[Official HOL module map](HOL_MODULES.md)

HOL₄ is the proof platform over the shared Rust HOL. Its first pass
connects datatype facts, derived rules, evaluation, simplification,
and goal refinement to the same manager and feedback interface.
H4 and HL are the study references. OpenTheory carries the checked
theorems used by these tools.

| Worked proof | What it exercises |
| --- | --- |
| [Option cases](#basic-provers-and-derived-rules) | Two constructor goals for a symbolic option, a fresh payload in the `SOME` branch, and proof reconstruction. |
| [BOSS evaluation](#boss-evaluation) | An explicit equation set, evaluation of the option scrutinee, and a theorem for the selected branch. |
| [BOSS simplification](#boss-simplification) | A conditional pair projection, local facts, and structured feedback about side conditions. |
| [Natural induction](#natural-induction) | A recursive definition, a base goal and successor goal, and simplification using the induction hypothesis. |
| [Matching inference](#matching-inference) | Select a theorem part or antecedent, instantiate it with a fixed premise, and retain the generality of the remaining conclusion. |

These proofs replay in the Rust OpenTheory reader. The simplification,
induction, and matching examples also run as native H4 and HL scripts.

This is Logic-layer work aimed at conceptual validity. Empirical adequacy
requires agreement with the running Plan on its declared inputs. Reflexive
consistency requires the generated Terms, Formulas, and Theorems to use the
same Feature bindings, types, and branch identities as the Plan. Dialectical
mediation keeps the Path, the Model's Feature decisions, and their Corpus
witnesses connected through the translation.
[Alignment charter](../../../../docs/ALIGNMENT-CHARTER-STATISTICAL-REFLECTION.md)

## Datatype facts and case computation

H4's option theory exports constructors and theorems through TypeBase.
Its constructor-family library uses the cases theorem for splitting,
while its computation library uses the case equations to reduce a term.
[Option theory](/home/pat/GitHub/HOL/src/coretypes/optionScript.sml:109) ·
[TypeBasePure](/home/pat/GitHub/HOL/src/1/TypeBasePure.sig:57) ·
[computeLib](/home/pat/GitHub/HOL/src/compute/src/computeLib.sml:385)

Rust's [OptionDatatype](hol_0/option.rs) collects the corresponding checked
OpenTheory facts. [`case_conv`](hol_1/conditional.rs) applies the equation for an explicit
`NONE` or `SOME` and returns an equality theorem. A symbolic option
has a cases theorem, but neither constructor equation applies until
the constructor is known. [HOL₃'s CaseTheory](hol_3/case_theory.rs) uses the same
constructors, case operator and equations to interpret ordered clauses
and prove that lowering preserves the selected clause and its result.
This slice covers option metadata and case reduction. H4's general
datatype declaration package remains further study.

## Managed proofs

[ProofSession](hol_4/proof_manager.rs) takes an initial sequent and applies
named [tactics](hol_2/tactics.rs) to open goals. Each step records the input goal, the new
subgoals, and the equality theorem when the step is a conversion. Undo
and redo move through the recorded steps. When every goal is closed,
the session applies the saved justifications to reconstruct the initial
theorem. This follows H4's [goalTree and Manager](/home/pat/GitHub/HOL/src/proofman/Manager.sig:5).

[ComputationSet](hol_4/compute.rs) uses explicit unconditional equations
and beta reduction to produce equality theorems in a bounded bottom-up
pass. The example session computes with the shared pair projections and
option case equations, then replays the resulting conjunction through
OpenTheory.

## BOSS evaluation

[`boss::EvalContext`](hol_4/boss.rs) assembles a computation set from
caller-supplied defining equations and the pair and option facts.
`eval` returns an equality theorem, `eval_rule` evaluates a theorem's
conclusion while retaining its hypotheses, and `eval_tac` uses the
equality to refine a goal. The same manager reports reductions for all
three entry points.

Registering option facts also enables selective evaluation for the
option case operator. It evaluates the scrutinee before either branch,
applies the matching case equation, and continues in the selected
branch. With a symbolic scrutinee, both branches stay deferred. The
test unfolds a definition and a pair projection before selecting the
`SOME` branch, then replays the proof. [H4 EVAL interface](/home/pat/GitHub/HOL/src/boss/bossLib.sml:85) ·
[H4 option computation rule](/home/pat/GitHub/HOL/src/coretypes/optionScript.sml:126)

## BOSS simplification

[`boss::SimpContext`](hol_4/boss.rs) assembles ordered, named theorem
groups for [HOL₁ contextual simplification](hol_1/simplify.rs).
`simp_conv` returns a checked equality using supplied facts,
`simp_rule` simplifies a theorem's conclusion using its hypotheses,
and `simp` refines a managed goal using its assumptions. This first
context takes explicit rewrite equations and conditional equations.

The shared [Manager](hol_4/manager.rs) reports entry into a consequent
under its antecedent, side conditions attempted and proved or left
unproved, and each accepted rewrite theorem. The Agent can inspect
these events and choose how to continue from the remaining goals.
The events use terms and theorems directly. [H4 trace interface](/home/pat/GitHub/HOL/src/simp/src/Trace.sig:5)

The same conditional pair proof runs in the two reference systems.

**H4, SML**

```sml
open HolKernel Parse boolLib bossLib;
val simp_pair = prove
  (``P ==> (if P then FST (source:'a, target:'b) else fallback) = source``,
   DISCH_TAC >> simp [pairTheory.FST]);
```

**HL, OCaml**

```ocaml
let simp_pair = prove
 (`P ==> (if P then FST (source:A,target:B) else fallback) = source`,
  DISCH_TAC THEN ASM_SIMP_TAC [FST]);;
```

Both scripts introduce `P` as a goal assumption. The Rust test also
simplifies the whole implication directly. It uses a guarded projection
equation to expose the difference between an unproved side condition
outside the implication and a proved one in its consequent. The finished
Rust theorem replays through OpenTheory.
[H4 simp](/home/pat/GitHub/HOL/src/boss/bossLib.sml:396) ·
[HL ASM_SIMP_TAC](../../../../ref/hol-light-ot/simp.ml#L529)

## Basic provers and derived rules

[`option_cases_on`](hol_4/basic_provers.rs) is the first BasicProvers
tactic. It splits a free option variable into `NONE` and `SOME x`,
substitutes the constructor into the goal and hypotheses, and justifies
both branches using the imported option cases theorem.
[`drule`](hol_4/drule.rs) supplies type-instantiating specialization,
existential elimination with a fresh witness, and disjunction
elimination. These rules build on the existing OpenTheory inferences.
[H4 Cases_on](/home/pat/GitHub/HOL/src/basicProof/BasicProvers.sml:296) ·
[H4 Drule](/home/pat/GitHub/HOL/src/1/Drule.sig:1)

## Matching inference

[`part_match`](hol_4/drule.rs) opens leading universal binders with fresh
variables and instantiates a selected part of the conclusion by
first-order matching. [The shared matcher](hol_1/theorem_match.rs)
checks the selected term up to bound-variable renaming and keeps both
term and type variables from the theorem's hypotheses fixed.
Rewriting uses the same matcher for the left side of an equation.

[`match_mp`](hol_4/drule.rs) matches the antecedent against a proved
premise, applies modus ponens, and rebinds quantified variables that
occur only in the consequent. In the worked proof, applying the rule
to a proof of `2 = 2` gives `∀y. (2,y) = (2,y)`. The Rust test also
supplies a premise hypothesis and checks that the resulting theorem
keeps it. [H4 MATCH_MP](/home/pat/GitHub/HOL/src/1/Drule.sml:1456) ·
[HL MATCH_MP](../../../../ref/hol-light-ot/drule.ml#L493)

**H4, SML**

```sml
open HolKernel Parse boolLib bossLib;
val rule = prove (``!x:'a. !y:'b. (x = x) ==> ((x,y) = (x,y))``, simp []);
val matched = MATCH_MP rule (REFL ``2:num``);
```

**HL, OCaml**

```ocaml
let rule = prove (`!x:A. !y:B. (x = x) ==> ((x,y) = (x,y))`, REWRITE_TAC[]);;
let matched = MATCH_MP rule (REFL `2:num`);;
```

## Natural induction

[`induct_on_natural`](hol_4/induction.rs) instantiates the imported
natural-number induction theorem with the goal's predicate. It opens a
base goal and a successor goal that carries the induction hypothesis.
The tactic handles a leading universal binder or a free natural
variable absent from the goal hypotheses. The manager can inspect and
solve each goal before reconstructing the original theorem.

The worked definition has two equations, `echo_nat 0 = 0` and
`echo_nat (SUC n) = SUC (echo_nat n)`.
Rust defines it using [primitive recursion](hol_0/recursion.rs), splits
the defining theorem with [`drule::conjuncts`](hol_4/drule.rs), and
registers the two equations with BOSS. `eval` checks a concrete input.
`simp` reduces the cases to reflexive equalities with the induction
hypothesis available in the successor case. OpenTheory replay checks
the resulting `∀n. echo_nat n = n` with its definition.

**H4, SML**

```sml
open HolKernel Parse boolLib bossLib;
val echo_nat_def = Define
  `(echo_nat 0 = 0) /\ (echo_nat (SUC n) = SUC (echo_nat n))`;
val echo_nat_id = prove (``!n. echo_nat n = n``,
  Induct_on `n` >> simp [echo_nat_def]);
```

**HL, OCaml**

```ocaml
let echo_nat = new_recursive_definition num_RECURSION
 `(echo_nat 0 = 0) /\ (!n. echo_nat (SUC n) = SUC (echo_nat n))`;;
let echo_nat_id = prove (`!n. echo_nat n = n`,
 INDUCT_TAC THEN ASM_REWRITE_TAC[echo_nat]);;
```

[H4 Induct_on](/home/pat/GitHub/HOL/src/basicProof/BasicProvers.sml:455) ·
[HL INDUCT_TAC](../../../../ref/hol-light-ot/nums.ml#L302)

## Manager and feedback

[Manager](hol_4/manager.rs) runs proof operations and computation through
one caller-supplied [Feedback](hol_4/feedback.rs) sink. The caller owns the
proof session and selects the equations and step budget for each run.
Events carry goals, terms, theorems, or errors that a caller can inspect,
retain, or render. Proof events report accepted steps, history changes,
completion, and failure. Compute events report the input, individual
equation and beta reductions, and the result or failure.

A computation can run on its own or refine a proof goal. In a proof,
each compute event identifies the tactic and goal position. A budget
failure can follow valid partial reductions, while the proof session
retains its original goals and redo history. An event reports an
observation. The theorem and its hypotheses remain the logical evidence.
See H4's [Feedback](/home/pat/GitHub/HOL/src/prekernel/Feedback.sig:1)
and [simplifier trace](/home/pat/GitHub/HOL/src/simp/src/Trace.sig:5)
for the corresponding interfaces.

## Open work after the first pass

The platform has an executable slice of each operation above. General
datatype induction, a wider contextual simpset, and higher-order
matching remain open. The native reference scripts and Rust replay
are two separate checks. The reading-list theorem still needs the
two-way H4 article exchange below.

### From Model and Feature to Corpus and Language

The proposed MetaFrame code-generation step produces typed decision terms
from a Plan's clauses and Feature bindings. LogicFrame supplies the Corpus
context in which those bindings have document keys and provenance. For the
reading list, the two Boolean Features become variables in the generated
HOL decision. The document keys stay with the evidence for instantiating
that decision on particular rows.

| Item | Reading-list example | Role in LogicFrame |
| --- | --- | --- |
| Term | The ordered clauses and the generated conditional. | Typed structure that Language can present and Logic can inspect. |
| Formula | The sentence that both decisions agree for every admitted Feature pair. | A claim with explicit inputs, interpretation, and scope. In HOL a formula is a Boolean term. |
| Theorem | A checked derivation of the agreement formula. | Proof evidence with its hypotheses, required axioms, and article dependencies. |
| Corpus witness | The originating Path, document key, realized Feature values, and action for a row. | Evidence that a particular theorem instance applies to that row, subject to the Feature correspondence. |

The existing bridge runs through `LogicFrame::structure_from_feature`,
which checks Feature admission, complete realization, and document
alignment before producing a Language Structure. The HOL payload and
its admission rule are proposed extensions of that handoff.
[Feature bridge](../../collections/dataset/logic_frame/logic.rs#L395) ·
[LanguageModule](../../collections/dataset/language/module.rs#L369)

### H4 source map for exchange and richer cases

| Source | What to study | Organon application |
| --- | --- | --- |
| [`OpenTheoryReader.sig`](/home/pat/GitHub/HOL/src/opentheory/reader/OpenTheoryReader.sig) and [`OpenTheoryReader.sml`](/home/pat/GitHub/HOL/src/opentheory/reader/OpenTheoryReader.sml) | `raw_read_article`, the definition callbacks, and `axiom_in_db`. | Check Rust's article in H4 with explicit resolution of definitions and premises. |
| [`OpenTheoryMap.sig`](/home/pat/GitHub/HOL/src/opentheory/OpenTheoryMap.sig) and [`OpenTheoryIO.sig`](/home/pat/GitHub/HOL/src/opentheory/postbool/OpenTheoryIO.sig) | The two directional symbol maps and `thm_to_article`. | Map the shared Boolean, product, option, and numeral symbols. Export H4's derivation for Rust to replay. |
| [`patternMatchesLib.sig`](/home/pat/GitHub/HOL/src/pattern_matches/patternMatchesLib.sig:361) | `PMATCH_CASE_SPLIT_CONV` and its constructor database and column heuristics. | Use its proof-producing case split as the model for turning overlapping typed rows into a decision tree while preserving first-match order. |
| [`constrFamiliesLib.sig`](/home/pat/GitHub/HOL/src/pattern_matches/constrFamiliesLib.sig) | Constructor families, distinctness and injectivity, case congruence, and theorems listing all possible constructors. | Start with the shared product and option laws so generated splits have a type-specific proof basis. |
| [`patternMatchesLib.sig`](/home/pat/GitHub/HOL/src/pattern_matches/patternMatchesLib.sig:411) | `PMATCH_REMOVE_REDUNDANT_CONV` and `PMATCH_IS_EXHAUSTIVE_COMPILE_CHECK`. | Study removal of a shadowed row and coverage as separate proof obligations. Carry the original clause index through lowering. |

The reading-list proof replays in Rust. The inspected H4 reader lacks
handlers for `defineConstList`, `hdTl`, `proveHyp`, `sym`, and
`trans`, which the earlier reading-list version 6 export used. The
exchange slice needs a compatible reader or an equivalent article
with supported commands and shared theory imports.
[H4 command dispatch](/home/pat/GitHub/HOL/src/opentheory/reader/OpenTheoryReader.sml:143) ·
[Rust article writer](object_write.rs)

### Exchange and Plan checks

| Slice | Build | Completion check |
| --- | --- | --- |
| 1 · Rust → H4 | Check the existing reading-list theorem in H4. Resolve the article commands, symbol map, definitions, and standard premises for this slice. | H4 derives the translated sequent. Record its hypotheses and the premises used to resolve the article's axiom requests. |
| 2 · H4 → Rust | Derive the same preservation statement in H4 and export it through OpenTheory. | Rust replays the H4 article. Compare both sequents up to mapped symbols and bound-variable renaming, and account for the required axioms and theory dependencies in both directions. |
| 3 · Typed case generation | Add a richer Feature case over a product containing an explicitly optional Feature. Derive a constructor split, check coverage, and prove the preservation of clause identity and action. | Exercise both option constructors, a failed guard, and an overlap in which the earlier clause wins. Show the source and target decision for each. Study certified redundant-row elimination after the split passes. |
| 4 · Corpus and Language handoff | Generate the decision Term, preservation Formula, and checked Theorem from a named Model and Plan. Carry Feature bindings and their Corpus witnesses through the existing Structure handoff. | LogicFrame can inspect the generated material against the originating stage, specialize the theorem on a witnessed row, and identify a row whose binding or interpretation is unavailable. |

For the richer case, keep the reading-list vocabulary. Give the Plan a
Boolean `mentions_graph` Feature and an explicitly optional Boolean
`long_enough` Feature. A present true length result and a true mention
select `Keep` first. An absent length result selects its own `Review`
clause. The wildcard selects `Review` for the rest. The last two clauses
share an action, so checking the original clause index tests whether the
generated tree preserves which case applied. The representation of
absence is part of the schema for this study. Mapping any actual nullable
column into that option type requires its own Feature interpretation.

The reading-list exchange and typed case are the proposed implementation
slices. The placement and admission of the HOL payload in Language remain
design work. [Grand plan](SPECULATIVE-HOL-PLAN.md)
