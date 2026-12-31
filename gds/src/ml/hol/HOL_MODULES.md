# HOL module map

Organon has one Rust HOL over OpenTheory. The level folders organize
implemented mechanisms. The `hol_0.rs` through `hol_4.rs` files
declare those modules and preserve the original import paths.

| Level | Modules to open | Responsibility |
| --- | --- | --- |
| **HOL₀ · Shared logic** | [bool](hol_0/bool.rs), [pair](hol_0/pair.rs), [option](hol_0/option.rs), [equal](hol_0/equal.rs), [definition](hol_0/definition.rs), [natural](hol_0/natural.rs), [natural laws](hol_0/natural_laws.rs), [natural evaluation](hol_0/natural_eval.rs), [recursion](hol_0/recursion.rs) | Boolean inference, shared datatype terms and facts, elementary equality conversions, and checked extension by definitions. |
| **HOL₁ · Structural transformation** | [conversion](hol_1/conversion.rs), [theorem matching](hol_1/theorem_match.rs), [rewrite](hol_1/rewrite.rs), [simplify](hol_1/simplify.rs), [conditional](hol_1/conditional.rs) | Match selected parts of theorems with fixed hypotheses. Compose rewrites and simplify terms in context, preserving the equality evidence. |
| **HOL₂ · Cases and goal refinement** | [pattern](hol_2/pattern.rs), [case program](hol_2/case_program.rs), [guard](hol_2/guard.rs), [tactics](hol_2/tactics.rs) | Bind patterns, evaluate ordered clauses, and use conversions and other rules as tactics. Tactics expose subgoals and their justification. |
| **HOL₃ · Theories of case programs** | [case theory](hol_3/case_theory.rs), [lowering](hol_3/lowering.rs), [coverage](hol_3/coverage.rs) | Denote ordered clauses as HOL terms. Prove preservation and clause congruence for the supported lowering, and derive coverage from its witness. |
| **HOL₄ · Proof platform** | [drule](hol_4/drule.rs), [basic provers](hol_4/basic_provers.rs), [induction](hol_4/induction.rs), [compute](hol_4/compute.rs), [BOSS](hol_4/boss.rs), [proof manager](hol_4/proof_manager.rs), [manager](hol_4/manager.rs), [feedback](hol_4/feedback.rs) | Compose derived rules, datatype tactics, evaluation and simplification, proof sessions, and structured feedback. |

## First implementation pass

The [HOL₄ guide](HOL_4_MODULES.md) records the worked proofs and their
limits. HZ supplied the starting examples for elementary inference.
H4 in SML and HL in OCaml are the ongoing implementation references.
OpenTheory supplies the shared theory imports and replay format.

The Common HOL API inventory is a separate view for the second pass.
Its seven groups cover functional utilities, type/term/theorem
utilities, syntax, theory commands, inference rules, theorems, and
fixity/parsing/printing. The folders above describe who owns a
mechanism. An inventory entry can therefore map to an implemented Rust
operation, an imported theorem, or work still to be done. When the
inventory begins, use the HZ manual's entry names and record the Rust
home, verification evidence, and any remaining gap for each entry.

## Shared types and proofs

**PAIR** lives in [pair.rs](hol_0/pair.rs). HL's `pair.ml` and H4's
`pairSyntax` and `pairLib` are references for the same Rust product
type, constructor, projections, and proof rules. HOL₂ consumes those
operations for pair patterns. HOL₄ registers the projection equations
for evaluation. The current pair module implements a subset of those
reference libraries. [HL pair](/home/pat/VSCode/Organon/ref/hol-light-ot/pair.ml) ·
[H4 pair syntax](/home/pat/GitHub/HOL/src/coretypes/pairSyntax.sig) ·
[H4 pair proof tools](/home/pat/GitHub/HOL/src/coretypes/pairLib.sig)

**BOOL** lives in [bool.rs](hol_0/bool.rs). It owns the imported Boolean
definitions and their basic inferences. The use of those facts depends on
the task. [conditional.rs](hol_1/conditional.rs) reduces conditionals by
proved equations, [guard.rs](hol_2/guard.rs) decides the case language's
closed Boolean guards, and [simplify.rs](hol_1/simplify.rs) uses local
Boolean facts during rewriting.

The [Subjectivity example](../../../examples/hol_subjectivity.rs) uses
HOL₀ and HOL₄ to derive a rule for reasoning by cases and replay it as
an OpenTheory article. [Two readings of Rose](../../../doc/concept-api/README.md#what-can-we-infer-before-we-know-which-noun-it-is)
show why that rule still works when the proposed alternatives coincide.

The common substrate remains at the root of `ml/hol`. [Terms](term.rs),
[types](types.rs), [theorems](theorem.rs) and [inference rules](rule.rs)
support all five folders. [Article replay](object_read.rs) and
[export](object_write.rs) carry their proofs across implementations.
Modules can share rules across levels. For example, HOL₃ reuses HOL₄'s
derived disjunction rule.

## Review the five-fold division

Use the case path to check whether the map shows how each operation
arises from the preceding logical material. At each fold ask what is
given, what operation it licenses, and what evidence it passes onward.

1. **HOL₀** supplies the possible forms and the facts that distinguish
   them. The [option cases theorem](hol_0/option.rs) covers `NONE` and
   `SOME x`. Its distinctness theorem separates the forms.
2. **HOL₁** uses an applicable equation or a proved guard to
   [reduce a particular expression](hol_1/conditional.rs). The result
   comes with an equality theorem.
3. **HOL₂** checks [patterns and bindings](hol_2/pattern.rs) and runs
   [ordered clauses](hol_2/case_program.rs). The result identifies the
   first applicable clause, its bindings, and its value for the input.
   A [tactic](hol_2/tactics.rs) takes a justified transformation up into
   a proof goal and determines what remains to establish.
4. **HOL₃** [denotes that choice](hol_3/case_theory.rs) in HOL and proves
   [what lowering preserves](hol_3/lowering.rs) and [where it covers](hol_3/coverage.rs).
   The proof makes the scope of the claim explicit.
5. **HOL₄** turns a cases theorem into [proof obligations](hol_4/basic_provers.rs)
   for a symbolic option. The [proof session](hol_4/proof_manager.rs)
   exposes the branches and joins their proofs into a theorem.

These are review questions for the division as the system grows. When
placement is unclear, trace the operation back to the fact that
licenses it and forward to the evidence its caller receives. The
[reading-list example](../../../examples/dataset_bf_path_query.rs)
connects concrete clause selection and its preservation theorem to a
Plan. The [managed option example](HOL_4_MODULES.md#basic-provers-and-derived-rules)
shows the symbolic split and proof reconstruction.

### Frame analogy for review

Use DataFrame and Polars as the analogy for the HOL₀ substrate, with
tables, computation, and plans. BaseFrame and GQL suggest the HOL₁
level of structural matching and transformation. MetaFrame suggests
the HOL₂ level, where patterns select alternatives and a Plan makes a
transformation part of goal-directed work. In Rust HOL, a conversion
supplies an equality theorem and `conv_tac` uses it to refine a goal.
The Frame correspondence is a design lens for reviewing placement.

This is Logic-layer work aimed at conceptual validity. Empirical
adequacy is checked against the evaluator and the Plan's actual inputs.
Reflexive consistency keeps types, bindings, and clause identities
aligned. Dialectical mediation keeps the originating Path and its
evidence connected to the theorem's application.
[Alignment charter](../../../../docs/ALIGNMENT-CHARTER-STATISTICAL-REFLECTION.md)
