# Grand Plan for HOL₀–HOL₄

[Official module map](HOL_MODULES.md) shows where the implemented
mechanisms live.

Build **one Rust HOL**, with five milestones that progressively let Organon **match a structure, choose what to do with it, and prove that the chosen computation preserves the meaning of the Plan**. OpenTheory remains the shared proof representation. HZ supplies the starting operations, HL supplies the route into rewriting, and H4 gives us both a richer account of pattern matching and the interoperability target.

This is **Logic-layer work aimed at conceptual validity**. Each milestone should give us a runnable example, an inspectable account of how it ran, and a precise statement of what its proof establishes.

## One example through all four layers

Start with the reading-list example we already have. It follows `REFERENCES` from `doc/0`, computes `mentions_graph` and `long_enough`, and carries the BaseFrame Path into the MetaFrame Plan. Extend the example to make both outcomes explicit: **Keep** a referenced note if both Features hold, otherwise **Review** it. A `MENTIONS` edge never enters the candidate set, so it never reaches either branch. [Reading-list example](/home/pat/VSCode/Organon/gds/examples/dataset_bf_path_query.rs:61)

| Layer  | What it contributes                                                                               | What we can inspect                                                                                      |
| ------ | ------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| **DF** | Document rows, typed columns, and the input values used to compute Features.                      | The rows and their document keys.                                                                        |
| **BF** | A GQL **Path** follows `REFERENCES` and binds the candidate documents.                            | Which documents matched and through which edges.                                                         |
| **MF** | An SML-style **Plan** takes the bindings and chooses `Keep` or `Review` using the typed Features. | The Feature values, the branch taken, and the originating Path.                                          |
| **LF** | A HOL theory states the case rule and the semantics of its lowering.                              | A theorem that the lowered decision selects the same branch as the source Plan for every admitted input. |

## Five milestones

| Milestone                     | Build                                                                                                                                                                                       | Completion check                                                                                                                                                                                                                                               |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **HOL₀ · Terms and theorems** | Use the existing typed terms, substitution, definitions, numeral conversions, and proof recording.                                                                                          | **Reached for the current slice.** Rust derives a fresh theorem, exports its proof, and the CakeML checker accepts it. [HOL₀ guide](/home/pat/VSCode/Organon/gds/src/ml/hol/HOL_0_MODULES.md:234)                                                   |
| **HOL₁ · Typed rewriting**    | Take HL’s `REWR_CONV` as the first study. Match an equation against a typed term, instantiate the equation, and return a theorem of the rewrite. Then compose rewrites inside larger terms. | Rewrite an expression such as `fst (x, y)` inside a larger term and independently replay the resulting proof. [HL rewriting](/home/pat/VSCode/Organon/ref/hol-light-ot/simp.ml:22)                                                                             |
| **HOL₂ · Cases and Plans**    | Represent ordered cases with typed bindings, guards, and a fallback. Give the `Keep`/`Review` Plan an explicit evaluation rule over the bindings BF supplies.                               | Run the same input fixture through the case evaluator and the lowered Plan. Show candidate keys, Feature values, and the branch taken, with examples that exercise both branches.                                                                              |
| **HOL₃ · Theories of Plans**  | Use H4’s `pattern_matches` as the reference for reasoning about case expressions. Prove coverage and show that lowering preserves first-match behavior for the supported case language.     | Export a theorem saying that the source clauses and their lowered decision agree for every input satisfying the stated schema and Feature assumptions. [H4 pattern matching](/home/pat/GitHub/HOL/src/pattern_matches/README)                                  |
| **HOL₄ · Exchange with H4**   | Map the shared types, constants, and theory dependencies through OpenTheory. Use H4 as the external interoperability check.                                                                 | H4 checks a Rust-produced proof for the worked slice, and Rust replays a corresponding H4-produced proof. Compare the conclusions and required axioms in both directions. [H4 article reader](/home/pat/GitHub/HOL/src/opentheory/reader/OpenTheoryReader.sig) |

The boundary to keep visible is the difference between **the evidence from this run** and **the theorem about the Plan**. The recorded Path and Feature values explain why `doc/2` took its branch. The HOL theorem says what the lowering preserves for *all* admitted inputs. Claiming that theorem for a particular DataFrame execution also requires a correspondence between the modeled operations and the operations that actually ran.

The first build slice is **HOL₁’s `REWR_CONV` over the terms we already have**. The reading-list example gives that work a destination without requiring a Frame integration before the rewrite itself can be checked.


## Division of the later milestones

These are design directions. Each milestone builds on the shared Rust HOL
terms, inference rules, and OpenTheory catalog.

| Milestone | Main subject | Study question |
| --- | --- | --- |
| HOL₁ | HL rewriting, conversions, and contextual simplification | How does a term transformation carry a checked equality? |
| HOL₂ | Typed cases, tactics, and MetaFrame Plans | How do ordered patterns determine a branch, and how does a conversion refine a goal? [HOL₂ module plan](HOL_2_MODULES.md) |
| HOL₃ | HOL theories of case semantics | Under which assumptions does a lowered decision preserve the source Plan? [HOL₃ module plan](HOL_3_MODULES.md) |
| HOL₄ | H4 interoperability and theory tools | Can Rust and H4 exchange a checked Plan proof, then use H4's pattern compilation to guide generation from Model and Feature into Corpus and Language? [HOL₄ module plan](HOL_4_MODULES.md) |

These milestones organize our work. Their boundaries can change as we study
HL and H4. HOL₁ begins with the [module study map](HOL_1_MODULES.md).

GraphFrame is a further destination for this study. Its relationship to the
DF → BF → MF → LF example needs a concrete graph operation and a separately
stated correspondence before the plan can claim an implemented connection.
