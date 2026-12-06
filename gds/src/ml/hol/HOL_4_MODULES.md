# HOL₄ Modules

HOL₄ asks **what MetaFrame can generate from a typed Plan, and what
LogicFrame can check and admit from that generation**. HOL₃ gives us the
ordered case semantics and a preservation proof for the reading-list
Plan. HOL₄ starts by exchanging that proof with H4, then studies H4's
theorem-producing pattern compiler for a richer Plan.
[HOL₃ guide](HOL_3_MODULES.md)

This is Logic-layer work aimed at conceptual validity. Empirical adequacy
requires agreement with the running Plan on its declared inputs. Reflexive
consistency requires the generated Terms, Formulas, and Theorems to use the
same Feature bindings, types, and branch identities as the Plan. Dialectical
mediation keeps the Path, the Model's Feature decisions, and their Corpus
witnesses connected through the translation.
[Alignment charter](../../../../docs/ALIGNMENT-CHARTER-STATISTICAL-REFLECTION.md)

## From Model and Feature to Corpus and Language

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

## H4 source map

| Source | What to study | Organon application |
| --- | --- | --- |
| [`OpenTheoryReader.sig`](/home/pat/GitHub/HOL/src/opentheory/reader/OpenTheoryReader.sig) and [`OpenTheoryReader.sml`](/home/pat/GitHub/HOL/src/opentheory/reader/OpenTheoryReader.sml) | `raw_read_article`, the definition callbacks, and `axiom_in_db`. | Check Rust's article in H4 with explicit resolution of definitions and premises. |
| [`OpenTheoryMap.sig`](/home/pat/GitHub/HOL/src/opentheory/OpenTheoryMap.sig) and [`OpenTheoryIO.sig`](/home/pat/GitHub/HOL/src/opentheory/postbool/OpenTheoryIO.sig) | The two directional symbol maps and `thm_to_article`. | Map the shared Boolean, product, option, and numeral symbols. Export H4's derivation for Rust to replay. |
| [`patternMatchesLib.sig`](/home/pat/GitHub/HOL/src/pattern_matches/patternMatchesLib.sig:361) | `PMATCH_CASE_SPLIT_CONV` and its constructor database and column heuristics. | Use its proof-producing case split as the model for turning overlapping typed rows into a decision tree while preserving first-match order. |
| [`constrFamiliesLib.sig`](/home/pat/GitHub/HOL/src/pattern_matches/constrFamiliesLib.sig) | Constructor families, distinctness and injectivity, case congruence, and theorems listing all possible constructors. | Start with the shared product and option laws so generated splits have a type-specific proof basis. |
| [`patternMatchesLib.sig`](/home/pat/GitHub/HOL/src/pattern_matches/patternMatchesLib.sig:411) | `PMATCH_REMOVE_REDUNDANT_CONV` and `PMATCH_IS_EXHAUSTIVE_COMPILE_CHECK`. | Study removal of a shadowed row and coverage as separate proof obligations. Carry the original clause index through lowering. |

The Rust reading-list article already replays in Rust. It declares
version 6 and uses `defineConstList`, `hdTl`, `proveHyp`, `sym`, and
`trans`. The inspected H4 reader recognizes the version header but has
no handlers for those five commands. The first exchange slice therefore
includes choosing a reader or producing an equivalent article with
supported commands and shared theory imports. Check the imported theorem
and its premise basis after the change.
[H4 command dispatch](/home/pat/GitHub/HOL/src/opentheory/reader/OpenTheoryReader.sml:143) ·
[Rust article writer](object_write.rs)

## Build order and checks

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
