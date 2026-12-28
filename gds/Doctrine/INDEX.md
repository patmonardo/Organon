# GDS Doctrine — Index and Navigation

Welcome. This is the Doctrine of the GDS Knowledge Agent system. It is the constitution
of the platform.

---

## Oculus

**How does the Directory describe a Field?** The [Rust study](../examples/dataset_directory.rs)
opens a saved Directory, asks for the fields of `/schemas/Field`, then
replays the Path. The field named `position` has a position of its own.
The [Dataset](../fixtures/collections/dataset/directory/) records the graph
that answers the question.

```sh
cargo run -p gds --example dataset_directory
```

| Question | Reading |
| --- | --- |
| What does each of the nine Components do? | [Oculus, §2](OCULUS/Oculus.md#2-frame-dataframe-and-the-three-frames) |
| How does a graph query become a replayable result? | [Node, Link and Path](REFERENCES/dataset/baseframe.md) |
| Why is Plan the middle term in Path : Plan and Plan : Logic? | [The Turning of the Two Wheels](../doc/ABSOLUTE-IDEA.md#planlogic-and-the-turning-of-the-two-wheels) |
| What distinguishes a Plan from its realization? | [Vijñāna, Plan, and manodhātu](OCULUS/oculus-metaframe-handoff.md#vijñāna-plan-and-manodhātu) |
| How far does a refusal travel? | [Exemplar 038](EXEMPLARS/dataset/038-feature-dependencies.md) |
| What ties a judgment to a document? | [Exemplar 040](EXEMPLARS/dataset/040-language-witness.md) |

The earlier curriculum remains below. Its example commands refer to the
[archived sources](../examples.old/) and [recordings](../fixtures.old/).
Only [current examples](../examples/) are Cargo targets. Some earlier
texts use `SemDataset` for the end of the pipeline. The current LogicFrame
has Corpus, Language and Logic.

## Method and history

1. [FOUNDING-CHARTER.md](FOUNDING-CHARTER.md) — Why the Doctrine exists and what it replaces
2. [PRINCIPLE-FOUNDATION.md](PRINCIPLE-FOUNDATION.md) — The high principle in one page
3. [WORKBENCH.md](WORKBENCH.md) — [Shell manual](WORKBENCH.md#shell-manual) and [BaseFrame collection](WORKBENCH.md#the-baseframe-collection)
4. [METHOD-HIERARCHY.md](METHOD-HIERARCHY.md) — Canonical Doctrine -> References -> Exemplars -> Examples -> Fixtures hierarchy
5. [WORKBENCH-SERVER.md](WORKBENCH-SERVER.md) — Server-side app direction for the Workbench

For a speculative visit to an Organon classroom, read
[The apostrophe survives](OCULUS/the-apostrophe-survives.md), an essay on
SML, RSX, RustScript and the Logic of Experience.

Then study the exemplars in order (see section below).

---

## The High Principle

**In one sentence**: The GDS Knowledge Agent executes scientific knowledge as a deterministic
traversal from Source through Absolute Reflection to Objectivity, where Principle gates the
emergence of Concept, and every stage is a readable Dataset artifact.

### Kernel Identity Statement

The GDS Kernel is the Knowledge Agent kernel pipeline. Its controlling fold is:

```text
form -> shell -> dataframe -> dataset
```

Form names the PureForm return. Shell is the runtime connector. DataFrame is the
immediate body. Dataset is the mediated semantic controller. The GDS Shell governs
one canonical DataPipeline:

```text
Frame -> Model:Feature::Plan -> SemDataset -> ShellPureFormReturn -> PureFormPrinciple
```

DataFrame is the immediate runtime body. Dataset is the mediated semantic controller.
SemDataset is the Concept-return end-view. The Shell unifies these as one addressable
pipeline for Knowledge Agents.

Forward-looking law: every RootAgent world projection must anchor to a root Dataset
through a SemDataset Principle (World Projection is valid only as rooted semantic projection).

**The Arc** (the only arc):

```
Source → Observation → Reflection (7 moments) → Principle → Concept → Judgment → Syllogism → Procedure
```

This arc is not negotiable. Shell program artifacts are read through it. Dataset artifacts embody it.

---

## The Exemplars (The Core Curriculum)

These are the canonical texts. Study them in order. Each exemplar is an expository document
that shows what a stage of the arc teaches.

### Foundation (Stages 1-2): Surface and Sources

1. **[001-frame-dsl.md](EXEMPLARS/dataset/001-frame-dsl.md)**
   File: `gds/examples/dataset_dsl_frame.rs`
   Teaches: The modern Dataset DSL surface. Observation begins.

2. **[002-corpus-readers.md](EXEMPLARS/dataset/002-corpus-readers.md)**
   File: `gds/examples/dataset_lf_corpus_source.rs`
   Teaches: How semantic intent enters through corpus sources. Observation deepens.

### Observation (Stage 2): Structure and Marking

3. **[003-tree-structures.md](EXEMPLARS/dataset/003-tree-structures.md)**
   File: `gds/examples/dataset_lf_language_tree_structures.rs`
   Teaches: Syntactic and semantic trees as first structural articulation. NLTK inheritance.

4. **[004-featstruct-model.md](EXEMPLARS/dataset/004-featstruct-model.md)**
   File: `gds/examples/dataset_mf_feature_structures.rs`
   Teaches: Feature structures as the symbolic algebra. The three-box form processor. Essence preparation.

### The Compiler (Bridge to Reflection)

5. **[005-compile-ir.md](EXEMPLARS/dataset/005-compile-ir.md)**
   File: `gds/examples/dataset_dsl_compile_ir.rs`
   Teaches: Program Features become Dataset artifacts. The compiler-IR makes it visible.

### External Program Artifact and Service Surface

6. **[006-external-shell-program-artifact.md](EXEMPLARS/shell/006-external-shell-program-artifact.md)**
   File: `gds/examples/dataset_dsl_compile_external_gdsl.rs`
   Teaches: The first external Shell program artifact compiled into Dataset artifacts.

7. **[007-applications-expository.md](EXEMPLARS/form/007-applications-expository.md)**
   File: `gds/examples/form_applications_expository.rs`
   Teaches: The Dataset-first Applications service boundary.

### Source Ecology and Structured Observation

8. **[008-stdlib-resources.md](EXEMPLARS/dataset/008-stdlib-resources.md)**
   File: `gds/examples/dataset_lf_corpus_source_stdlib.rs`
   Teaches: Curated resources as stable source commitments.

9. **[009-json-semantic-form.md](EXEMPLARS/dataset/009-json-semantic-form.md)**
   File: `gds/examples/dataset_io_json.rs`
   Teaches: JSON lowered into observed semantic tree form.

10. **[010-xml-html-semantic-form.md](EXEMPLARS/dataset/010-xml-html-semantic-form.md)**
    File: `gds/examples/dataset_io_xml_html.rs`
    Teaches: Markup lowered into observed document tree form.

### Reflection, Principle, and Concept Emergence

11. **[011-dataframe-macros-reflection.md](EXEMPLARS/dataframe/011-dataframe-macros-reflection.md)**
    File: `gds/examples/dataframe_macros_reflection.rs`
    Teaches: DataFrame macros as the Reflection engine.

12. **[012-select-filter-principle.md](EXEMPLARS/dataframe/012-select-filter-principle.md)**
    File: `gds/examples/dataframe_select_filter.rs`
    Teaches: Select/filter operations as Principle evaluation.

13. **[013-series-concept-surface.md](EXEMPLARS/dataframe/013-series-concept-surface.md)**
    File: `gds/examples/dataframe_series_concept.rs`
    Teaches: Series as Concept surface.

### Judgment, Syllogism, Inference, and Procedure

14. **[014-expr-pipeline-judgment.md](EXEMPLARS/dataframe/014-expr-pipeline-judgment.md)**
    File: `gds/examples/dataframe_expr_pipeline.rs`
    Teaches: Expr pipelines as Judgment.

15. **[015-order-group-syllogism.md](EXEMPLARS/dataframe/015-order-group-syllogism.md)**
    File: `gds/examples/dataframe_order_group.rs`
    Teaches: Order/group operations as Syllogism.

16. **[016-join-operations-inference.md](EXEMPLARS/dataframe/016-join-operations-inference.md)**
    File: `gds/examples/dataframe_join_operations.rs`
    Teaches: Joins as cross-population Inference.

17. **[017-streaming-dataset-procedure.md](EXEMPLARS/dataset/017-streaming-dataset-procedure.md)**
    File: `gds/examples/dataset_bf_streaming_procedure.rs`
    Follow the same ten observations across two different batch partitions.

18. **[018-streaming-lazy-deferred.md](EXEMPLARS/dataset/018-streaming-lazy-deferred.md)**
    File: `gds/examples/dataset_bf_streaming_lazy.rs`
    Follow an empty first batch through a lazy filter and recover the five later matches.

19. **[019-expr-basic-judgment-grammar.md](EXEMPLARS/dataframe/019-expr-basic-judgment-grammar.md)**
    File: `gds/examples/dataframe_expr_basic.rs`
    Teaches: Expr as reusable Judgment grammar.

20. **[020-framing-chunking-pureform.md](EXEMPLARS/form/020-framing-chunking-pureform.md)**
    File: `gds/examples/form_framing_chunking.rs`
    Teaches: Framing and chunking as PureForm shape.

### Namespaces and Artifact Persistence

21. **[021-array-namespace-observation.md](EXEMPLARS/dataset/021-array-namespace-observation.md)**
    File: `gds/examples/dataset_dsl_namespace_array.rs`
    Teaches: Array namespace as fixed-arity Observation.

22. **[022-list-namespace-observation.md](EXEMPLARS/dataset/022-list-namespace-observation.md)**
    File: `gds/examples/dataset_dsl_namespace_list.rs`
    Teaches: List namespace as variable-arity Observation.

23. **[023-string-namespace-observation.md](EXEMPLARS/dataset/023-string-namespace-observation.md)**
    File: `gds/examples/dataset_dsl_namespace_string.rs`
    Teaches: String namespace as text-form Observation.

24. **[024-catalog-extension-persistence.md](EXEMPLARS/dataset/024-catalog-extension-persistence.md)**
    File: `gds/examples/dataset_io_catalog_extensible.rs`
    Teaches: Catalog extension as artifact persistence.

25. **[025-graphframe-catalog-write.md](EXEMPLARS/dataset/025-graphframe-catalog-write.md)**
    File: `gds/examples/dataset_io_catalog_graphframe.rs`
    Teaches: GraphFrame catalog writes as graph artifacts.

26. **[026-semantic-meta-pipeline.md](EXEMPLARS/dataset/026-semantic-meta-pipeline.md)**
    Earlier account of the relation between Corpus and Language Model.

27. **[027-model-feature-plan-middle.md](EXEMPLARS/dataset/027-model-feature-plan-middle.md)**
    File: `gds/examples/dataset_mf_model_feature_plan.rs`
    Teaches: Model:Feature::Plan as the hard Middle where DataFrame body becomes Dataset form.

28. **[028-dataframe-intuition.md](EXEMPLARS/dataframe/028-dataframe-intuition.md)**
    File: `gds/examples/dataframe_intuition.rs`
    Teaches: DataFrame as Intuition, the first formed body reflected by Model:Feature::Plan.

### Shell and the Ideal Register Language

29. **[029-shell-compute-protocol.md](EXEMPLARS/shell/029-shell-compute-protocol.md)**
    File: `gds/examples/shell_compute_protocol.rs`
    Teaches: GDS Shell as the unified compute protocol — how DataFrame and Dataset are two registers at one address, and how the shell projects both to PureFormPrinciple.

30. **[030-ideal-dataframe-dsl.md](EXEMPLARS/shell/030-ideal-dataframe-dsl.md)**
    File: _(design fiction — no source file)_
    Teaches: What the ideal DataFrame DSL would look like if designed from the Shell's perspective downward — the negative space the Shell leaves and the register contract it implies.

31. **[031-shell-model-first.md](EXEMPLARS/shell/031-shell-model-first.md)**
    File: `gds/examples/shell_model_first.rs`
    Teaches: Shell-first entry into the Model moment before descending into `dataset_mf_model_feature_plan.rs`.

### Procedure Doctrine

32. **[032-pathfinding-procedure-facade.md](EXEMPLARS/procedures/032-pathfinding-procedure-facade.md)**
    File: `gds/examples/proc_pathfinding_procedure.rs`
    Teaches: Pathfinding Procedure as the public routing form: application -> facade -> storage -> computation.

### Algorithm Workbooks

33. **[033-bfs-dfs-traversal-workbook.md](EXEMPLARS/algorithms/033-bfs-dfs-traversal-workbook.md)**
    File: `gds/examples/proc_pathfinding_procedure.rs`
    Teaches: BFS and DFS as the first Pathfinding workbook pair: frontier-level traversal and branch-first traversal.

### Dataset Analytics

34. **[What counts as an observation in BaseFrame?](EXEMPLARS/dataset/034-baseframe-gql.md)**
    Follow Token and Lemma identities through a GQL match, then trace unigram surprisal to the occurrences behind each count.

35. **[Which examples still need a lesson?](EXEMPLARS/dataset/035-doctrine-dataset.md)**
    Run a BaseFrame query over the [Doctrine Dataset](DATASET/baseframe.json) and trace each result to its source entry.

36. **[Which verb belongs to this sentence?](EXEMPLARS/dataset/036-sentence-scope.md)**
    Follow two sentences to one shared subject. Test which candidate verb each sentence actually uses.

37. **[Why is the cat undetermined?](EXEMPLARS/dataset/037-document-judgment.md)**
    Hold the documents fixed and change one premise. Follow the judgment through the [three Frames](WORKBENCH.md#one-document-three-frames).

38. **[How far does a refusal travel?](EXEMPLARS/dataset/038-feature-dependencies.md)**
    Change a single Feature mark. Compare the Plan’s prediction with the returned columns and the ground for each refusal.

39. **[Can a rejected annotation become admissible?](EXEMPLARS/dataset/039-corpus-guideline.md)**
    Read the same tag under two guidelines and check what remains stale.

40. **[Can we keep a witness without assigning a truth value?](EXEMPLARS/dataset/040-language-witness.md)**
    Reopen a Language judgment and trace each value to its source.

41. **[Which document defeats a universal claim?](EXEMPLARS/dataset/041-logic-counterexample.md)**
    Change the quantifier over two documents and find the evidence that decides each sentence.

42. **[Which roll costs more?](EXEMPLARS/dataframe/042-type-judgment.md)**
    Compare two type-correct Plans and find the order that exposes a pricing error.

43. **[Did the event happen after the trigger?](EXEMPLARS/dataframe/043-clock.md)**
    Shift the clock origin to test coercion, casting and the treatment of missing observations.

44. **[Which events remain undecided?](EXEMPLARS/dataframe/044-predicates.md)**
    Compare two detector rules across all nine Boolean input pairs and account for every event.

45. **[Can the witness change?](EXEMPLARS/dataframe/045-scope.md)**
    Reverse the order of two quantifiers and move a filter across the grouping step.

46. **[How does the run return to the event?](EXEMPLARS/dataframe/046-windows.md)**
    Use ordered windows to compare individual events with their runs and their predecessors.

---

## The References

When an exemplar points to a reference, consult that file for deeper definition.
References are organized by topic, not by project.

### Form

- [pureform.md](REFERENCES/form/pureform.md) — Kernel Form/Context/Morph shape language
- [seven-moments.md](REFERENCES/form/seven-moments.md) — The seven moments of Reflection. Absolute Reflection as threshold.
- [relative-reflection.md](REFERENCES/form/relative-reflection.md) — Moments 1-6 of Reflection
- [absolute-reflection.md](REFERENCES/form/absolute-reflection.md) — Moment 7, threshold before Principle
- [principle-evaluation.md](REFERENCES/form/principle-evaluation.md) — Principle as nomological gate before Concept
- [concept-emergence.md](REFERENCES/form/concept-emergence.md) — Concept as post-Principle scientific object

### Shell

- [program-features.md](REFERENCES/shell/program-features.md) — Runtime feature envelope read by the Shell
- [grammar.md](REFERENCES/shell/grammar.md) — External Shell program artifact syntax and reading rule

### DataFrame

- [dataframe.md](REFERENCES/dataframe/dataframe.md) — The root DSL and its Frame, LazyFrame and Plan Components
- [What does a DataFrame know about its types?](REFERENCES/dataframe/type-determination.md) — Schema inspection, catalog projection and the limits of type agreement
- [dataframe-intuition.md](REFERENCES/dataframe/dataframe-intuition.md) — DataFrame as Intuition and first formed body
- [frame-dsl.md](REFERENCES/dataframe/frame-dsl.md) — Dataset authoring over DataFrame execution
- [modeling-credos.md](REFERENCES/dataframe/modeling-credos.md) — Best-practice credos for DataFrame/Dataset model creation across tabular, relational, and graph projections
- [plan.md](REFERENCES/dataframe/plan.md) — Dataset Plan and its relation to the DataFrame logical plan

### Dataset

- [core-concepts.md](REFERENCES/dataset/core-concepts.md) — Dataset, DataFrame, Mark, Feature, Pipeline, Compilation, Artifact
- [BaseFrame](REFERENCES/dataset/baseframe.md) — Node, Link and Path in graph matching, Polars execution and replay
- [namespace-invariants.md](REFERENCES/dataset/namespace-invariants.md) — Canonical nine-moment module homes and shim policy
- [corpus-structures.md](REFERENCES/dataset/corpus-structures.md) — Documents, spans, annotations, and source identity
- [io-and-readers.md](REFERENCES/dataset/io-and-readers.md) — Source loading discipline
- [provenance.md](REFERENCES/dataset/provenance.md) — Required lineage fields for artifacts
- [structured-sources.md](REFERENCES/dataset/structured-sources.md) — JSON/XML/HTML as observed form
- [stdlib-resources.md](REFERENCES/dataset/stdlib-resources.md) — Curated resources as source commitments
- [tree-structures.md](REFERENCES/dataset/tree-structures.md) — Observed tree structure
- [tree-dsl.md](REFERENCES/dataset/tree-dsl.md) — Operations over tree artifacts
- [feature-structures.md](REFERENCES/dataset/feature-structures.md) — Symbolic semantic marking algebra
- [unification.md](REFERENCES/dataset/unification.md) — Merging compatible feature structures
- [modality.md](REFERENCES/dataset/modality.md) — Execution status of marks/features
- [ontology-images.md](REFERENCES/dataset/ontology-images.md) — Runtime-readable images of semantic intent
- [compilation.md](REFERENCES/dataset/compilation.md) — DatasetCompilation as compiler graph
- [semantic-pipeline.md](REFERENCES/dataset/semantic-pipeline.md) — SemDataset as the Semantic Graph Meta Pipeline
- [model-feature-plan.md](REFERENCES/dataset/model-feature-plan.md) — Model:Feature::Plan as the Essence Middle
- [artifact-materialization.md](REFERENCES/dataset/artifact-materialization.md) — Records, relations, properties, provenance
- [attention-reports.md](REFERENCES/dataset/attention-reports.md) — Feature evaluation inspection records
- [graphframe-intelligence.md](REFERENCES/dataset/graphframe-intelligence.md) — Speculative doctrine: Dataset as SDSL builder, GraphFrame as application intelligence species
- [graphform-taxonomy.md](REFERENCES/dataset/graphform-taxonomy.md) — First GraphForm taxonomy grounded in Dataset formal components
- [graphfeaturegrammarform-v1.md](REFERENCES/dataset/graphfeaturegrammarform-v1.md) — Concrete v1 spec under the current GraphFeatureGrammarForm name
- [graphfeaturegrammar-formal.md](REFERENCES/dataset/graphfeaturegrammar-formal.md) — Full formal layer: syntax, typing, derivation, normalization, and conformance obligations
- [intelligent-wrappings.md](REFERENCES/dataset/intelligent-wrappings.md) — Unified wrapping lattice across DataFrame, Dataset, GraphStore, algorithms, and ML pipelines

### GDS Kernel

- [zeroCopy-boundary.md](REFERENCES/gds-kernel/zeroCopy-boundary.md) — The kernel-agent contract at Absolute Reflection
- [three-tier-architecture.md](REFERENCES/gds-kernel/three-tier-architecture.md) — Core Kernel, SemDataset discourse platform, and RealityFabric delivery layer
- [sprint-to-adi.md](REFERENCES/gds-kernel/sprint-to-adi.md) — Get-something-working sprint path to Artificial Dataset Intelligence
- [end-state-and-closed-specification.md](REFERENCES/gds-kernel/end-state-and-closed-specification.md) — End-oriented Kernel target and closed specification discipline

### Procedures

- [pathfinding-procedure-facade.md](REFERENCES/procedures/pathfinding-procedure-facade.md) — Procedure routing contract for Pathfinding facades

### Algorithms

- [pathfinding-bfs-dfs-traversal.md](REFERENCES/algorithms/pathfinding-bfs-dfs-traversal.md) — BFS/DFS traversal pair as the first Pathfinding workbook reference

### Philosophy

- [hegel-objectivity.md](REFERENCES/philosophy/hegel-objectivity.md) — Procedure as Process
- [kant-synthesis.md](REFERENCES/philosophy/kant-synthesis.md) — Observation stage

---

## Architecture Quick Reference

### The Three Worlds

| World   | Language          | Role                                                               |
| ------- | ----------------- | ------------------------------------------------------------------ |
| Kernel  | Rust              | Executes the world forward (PureForm, graph algorithms)            |
| Agent   | TypeScript        | Evaluates conditions and makes decisions (Relative Form Processor) |
| Dataset | Rust/TS interface | Semantic model builder (names, marks, artifacts)                   |

### The Arc (8 Stages)

| Stage | Name        | Question                 | Output                                  |
| ----- | ----------- | ------------------------ | --------------------------------------- |
| 1     | Source      | What is the origin?      | Source artifact                         |
| 2     | Observation | What is observed?        | Observation artifact (structure, marks) |
| 3-4   | Reflection  | What is the essence?     | Reflection table (7 moments)            |
| 5     | Principle   | Does it satisfy the law? | Principle evaluation record             |
| 6     | Concept     | What is it named?        | Concept record (post-Principle)         |
| 7     | Judgment    | How is it determined?    | Judgment table                          |
| 8     | Syllogism   | What is concluded?       | Inference table                         |
| 9     | Procedure   | What is emitted?         | Process records (all artifacts)         |

### The ZeroCopy Boundary

At **Absolute Reflection (Moment 7)**, both kernel and agent read the same shape data
without marshaling. This is where Principle is evaluated and Concept is permitted to emerge.

---

## Maintenance and Extension

### For Maintainers

1. All changes should fit the arc
2. New features are new stages or sub-stages, not new options
3. Update the exemplars first; reference docs follow
4. All artifacts must carry provenance
5. Verify ZeroCopy correctness at the Principle boundary

### For Contributors

1. Identify which stage your contribution serves
2. Write or update an exemplar showing it in context
3. Update reference docs based on what the exemplar teaches
4. Ensure provenance is carried through
5. Link to the arc clearly

### For Reviewers

1. Does the change fit the arc?
2. Are the exemplars updated?
3. Is provenance preserved?
4. Is the ZeroCopy boundary still clean?
5. Does it read as Doctrine, or as scattered notes?

---

## Archived Documentation

The previous `/gds/doc` directory contained ~100 scattered working notes, proposals, and
project-specific reviews. These have been archived in `doc_archive/` with an index.

If you are looking for old documentation:

- See `doc_archive/INDEX.md` for a mapping of old doc names to new Doctrine locations
- Most old docs have been distilled into exemplars or reference docs
- Some old docs are project-specific and have been kept as-is in the archive

---

## The High Covenant

The Doctrine is written in a single voice: the voice of the system explaining itself through
canonical examples and settled reference material.

This is not scattered notes. This is not unfinished proposals. This is the constitution.

Read the exemplars in order. Consult the references when you need depth. Build something
using the same pattern. You now own the system.

The arc is canonical. The zero-copy boundary is sacred. Principle comes before Concept.
Procedure is entry into Objectivity. Everything else serves the examples.

Welcome to the Doctrine.
