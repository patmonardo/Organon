# GDSL definition: design (slices 1 to 3)

Status: draft for the author to correct, 2026-11-13. Nothing here is built. Layer: Kernel, and the Kernel/Agent boundary.
Target: rationale coherence. This is deliberately a gentle, grounded step: it fixes what is already known and
leaves open what is not. It builds on `GDSL-PROGRAM-FEATURES-SPEC.md` (the six tiers and a grammar sketch) and
`GDSL-PLAN-LANGUAGE-PROPOSAL.md` (the design stance), which it does not repeat.

Terminology update (2026-11-15): this draft's identification of a Kernel `Mark` with a
`FeatStruct` is superseded. The preparation API now calls that partial content
`JudgmentInput.structure`. A reflective Mark is a Term of a Dharma; its assignment to
a representation remains to be designed. See `VOCABULARY-CLASHES.md`.

Marks: **(author)** an author statement, **(spec)** from `GDSL-PROGRAM-FEATURES-SPEC.md`, **(code)** read in the
code, **(proposed)** the implementer's proposal, to be confirmed.

## 0. Governing principle (author): a Program is a graph

**(author)** A Program is a graph. The Form Program is **executed as a graph**. A Form is not dead matter to be
parsed and filed; it is structure that runs. Everything below must be read under this principle, and where a section
below speaks of a "record" or a "list of statements" it means the *copy form* of the graph (what travels over TSJSON, what a
frame stores), not what a Program is.

**(code)** `FORMSHAPE-EXECUTABLE-GRAPHS.md`: the Factory (`projection/factory`) lays down the Primal Image, the GraphStore;
the Eval (`projection/eval`) runs on it, through three ISAs (`procedure`, `ml`, `form`), the Form being the triadic synthesis of Procedure
and ML. **(author)** The three top-level ISAs are dispatchers: `projection/eval/algorithm` dispatches to `procedures/` (algorithms),
`projection/eval/pipeline` to `procedures/pipelines`, and `projection/eval/form` to the top-level `form/`. So the Form Server's
logic is all in `form/`; `applications/form` and `projection/eval/form` are container dispatchers around it.
**(code)** In `form/`: `program.rs` (ProgramSpec, ProgramFeatures), `link.rs` (`FormLinker`: deterministic linking of a GivenForm
Program into a `LinkedExecutableForm`), `operation.rs` (the typed instruction language `FormVmOperationKind`:
`EstablishPrinciple`, `ProjectApplication`, `DetermineGraph{binding}`, `ConstituteTask`, `ExecuteTask{runtime}`,
`InvokeOperator{service, operator}`, `CollectEvidence`, `ReturnForm`, `DeferredCompatibility`), `vm.rs` (the root FormVM,
lifecycle `Created, Loaded, PrincipleEstablished, Linked, ApplicationProjected, FeaturesArticulated, ReadyForEvaluation,
Evaluating, Returned | Canceled | Faulted`; "empirical execution remains outside Form core and reports its result back into
the lifecycle"), `server.rs` (run ids, control state, management records). Today the linked operations are a sequence
(`sequence: u64`); a graph appears only as an operation (`DetermineGraph`), not as the shape of the Program itself.

**(proposed)** What the principle asks of this design:

- **The Program is loaded as a GraphStore.** Statements are nodes (labelled by kind), references are relationships (typed by role:
  `FROM`, `FOR`, `ON`), clauses are child nodes. It enters through the Factory, which is one more reason `projection/factory`
  is to be rewritten onto the graphstore and graphframe system: a Program is among the first things it has to build.
- **Static semantics are graph constraints.** Unprovided reference = a dangling edge; ill-typed = a relationship whose endpoint labels are wrong; cyclic = a
  cycle; dependency order = topological layers. These are graph procedures, and the Dataset side already has their
  Polars counterparts (`Dag` closure, layers, `order_by`, typed edges). The refusal vocabulary (section 4) is unchanged;
  what changes is *how* it is computed (a graph computation over the Program graph, not a Rust loop over a list).
- **Execution runs over the graph.** Control and structure belong to the graph engine (Pregel-style supersteps, procedures, the Form ISA);
  each node's *payload* (a Plan, a Feature and its Mark, a Formula) executes in Rust and Polars, as the execution rule below says.
  So the Dataset and Frames of the earlier sections are what the nodes *carry and produce*; the graph is what *runs*.
- **Open, and not assumed:** which engine runs it (the Form ISA, Pregel, a Procedure pipeline), and how a superstep
  hands a node's payload to the Dataset side. Section 5's lowering table is the node-payload half only.

## 1. Position

- **(author)** GDSL is *shared* between the Kernel (Rust, Determinative) and the Agent (TS, Reflective). Each has its
  own interpreter. All Programs the Form Server receives are passed to the Shell: a Program is a Shell Script.
- **(proposed)** So GDSL has **one definition and two interpreters.** The definition is what is shared: the abstract
  syntax (section 3) and the static semantics (section 4). The dynamic semantics differ by side: the Kernel lowers a
  checked Program onto Frames (section 5); the Agent's interpretation is the Agent's own and is not specified here.
- **(proposed)** Until a parser exists (slice 4), a Program is carried as a record: the copy form of its graph (a list of
  structured features whose references are edges). That is already the TSJSON wire form, so the Shell path can be
  implemented and tested without a parser.
- Not a Prolog fact scripter **(author)**: a Program is *checked* (admitted or refused, with a ground) before it is
  lowered, and lowered onto typed objects, not asserted as facts.

## 2. Two things called "Program" today

- **(code)** `form::program::ProgramFeatures { program_name, selected_forms, features: Vec<ProgramFeature { kind,
  value, source }> }`: epistemic declarations. 18 kinds (`ProgramFeatureKind`). Flat, with one string `value`.
- **(code)** `form::program::FormShape { shape, context, morph }`, with `morph.patterns` an operator chain
  (TS: `logic/src/schema/program.ts`, `GdsFormProgram`, whose `morph.steps` are `form`, `judge`, `syllogize`). This is the
  Form ISA: what the kernel executes. `ProgramSpec` carries both. Only `OperatorPattern` features become opcodes
  (`ProgramFeatures::opcodes`).

**(proposed)** GDSL is the *feature* level. The operator chain is its lowest target, reached through `procedure` and
`OperatorPattern`; this note does not define the ISA.

## 3. Abstract syntax (slice 1)

The flat `ProgramFeature { kind, value, source }` cannot hold the grammar's blocks (`concept Name from obs { identity f;
mark m; }`). **(proposed)** The structured record, JSON-able (it is the wire form) and one row per statement when
stored as a frame:

```
Statement {
  kind:    ProgramFeatureKind      // one of the 18
  name:    String                  // the name this statement defines (empty for use/module clauses)
  refs:    Vec<(role, name)>       // what it points at: ("from","orders"), ("for","Order"), ("on","orders_obs")
  clauses: Vec<Clause>             // its block: (keyword, args), each a sub-feature (Condition, Inference, Subfeature)
  source:  String                  // the GDSL phrase, kept for provenance
}
Program { name, selected_forms, statements: Vec<Statement> }
```

`ProgramFeature` stays as the flat, lowered view (`Statement` to `ProgramFeature` is one row per statement or clause,
as `ProgramFeatures` is today). **(proposed)** The *language definition itself is data*: a table of constructs (section 4) shipped to both sides.

## 4. Static semantics (slice 2)

**(spec)** Grammar sketch, with each construct's references and clauses. **(proposed)** The columns `requires`
and `provides` are the new content; they make the sketch checkable.

| Construct | Kind | Refs (role: kind) | Clauses | Provides |
|---|---|---|---|---|
| `module <q.name>` | SpecificationBinding | none | none | the program identity |
| `use <module.path>` | Import | none | none | a module dependency |
| `source <kind> <n> : <fmt>` | Source | none | none | source `n` |
| `appearance <n> from <s> {...}` | Observation | from: Source | `key f`, `retain fs`, `derive m = expr` | observation `n` with fields (key, retained, derived marks) |
| `reflection <n> for <o> {...}` | Reflection | for: Observation | `stage s`, `culminate mark` | reflection `n`; rows `(entity_id, moment, stage_name, essence_mark, value)` |
| `logogenesis <n> for <o> {...}` | Logogenesis | for: Observation; from: Reflection | `unfold law` | law form `n` |
| `mark <n> on <o> := expr` | Mark | on: Observation | none | mark `n` |
| `concept <N> from <o> {...}` | Concept | from: Observation | `identity f`, `mark m` | concept `N` |
| `judgment <n> for <C> {...}` | Judgment | for: Concept | `infer label when cond` | judgment labels |
| `syllogism <n> for <C> {...}` | Syllogism | for: Concept | `middle t`, `conclude label when cond` | conclusion labels |
| `principle <n> for <C> {...}` | Principle | for: Concept | `require judgment-label`, `unify ...`, `infer label when cond` | a gate on `C` |
| `query <n> := select fs from C where cond` | Query | from: Concept | none | result projection `n` |
| `procedure <n> {...}` | Procedure | none | `emit stage dataset` | artifact stage |

Checking a Program is **admission**, the mechanism we already use for Features and Language modules (the Feature
dependency DAG, `Logic::admit_all`). **(proposed)** Statements are admitted in dependency order, each with a verdict and
a ground:

| Refusal | Ground |
|---|---|
| `duplicate` | a name defined twice in one namespace |
| `unprovided` | a reference names nothing defined |
| `ill-typed` | a reference points at the wrong kind (`appearance ... from <a Concept>`); typed by a Taxonomy of kinds |
| `cyclic` | the references form a ring |
| `malformed` | a required clause is missing (`concept` without `identity`), or names a field its observation does not have |
| `depends-on-refused` | it points at a refused statement |

An admitted Program is the Program the Shell runs. A refused one is returned with its rows (statement, reason, ground): the
Agent's input for responding. Condition and `derive` expressions are a separate question (section 8, question 3).

## 5. Dynamic semantics for the Kernel (slice 3)

**(proposed)**, to be confirmed construct by construct. Rows marked * are the clearest.

| Construct | Lowers to |
|---|---|
| `source` | a Corpus Source, or a Dataset table; a graph source is the Object side (GraphFrame) and out of scope here |
| `appearance` * | a `Plan` over the source: `retain` = `Plan::project`, `derive m = expr` = an additive `Feature` |
| `mark` * | a `FeatureMark`: the Feature plus a Mark (`FeatStruct`) whose attribute is the mark's name |
| `concept` | a Model: `ModelSpec` with the marks as its Features and `identity` as its key |
| `judgment`, `syllogism`, `infer` | `Formula` rows for the Logic (parsed by NLTK's logic parser) |
| `principle` | a gate: `require l` holds only if label `l` is proved or true of the layer (`FirstOrder::holds` / `prove`) |
| `reflection` | the 7-moment artifact table; its kernel semantics are not defined here |
| `query` * | a `Plan` (select, filter) that yields a result frame |
| `procedure` | an artifact stage: `LogicFrame::then`, written as an instance |

The Shell path, before any parser: `Program` (record) -> check (section 4) -> lower (this section) -> `LogicFrame::build` ->
receipt (the verdict rows). `GdsShell::submit(program)` is the one new verb.

## 6. Order of work

1. Define `Statement`/`Program` in Rust (`form/`) and the matching zod schema in TS; ship the construct table (section 4)
   as data both load. The flat `ProgramFeature` stays.
2. The checker: `Program::check() -> (admitted, refused)`, using the existing Dag, a Taxonomy of kinds and the refusal
   vocabulary. Tiers 1 to 4 first (Source, Observation, Reflection, Mark, Concept).
3. Lowering for the clearest rows (`appearance`, `mark`, `query`), then the rest.
4. `GdsShell::submit`: check, lower, build, receipt. Replace the Stage 5 behaviour that treats every feature as a formula.
5. Only then, the parser (slice 4): text to `Program`, and a printer back.

## 7. The Agent side

**(author)** The Agent has its own GDSL interpreter. **(not found)** I did not find a module by that name in the TS:
`logic/src/schema/program.ts` is the boundary contract; `logic/src/relative/form/dialectic/` interprets a Dialectic IR; `model/src/sdsl/`
is the front-end; `relative/form/dialectic/active-ground.ts` notes that GDSL "no longer contains agent/discursive kernel
surfaces" (moved out of `@organon/gdsl`). The shared part proposed above (section 1) is the Program record and the
construct table; the Agent's interpreter consumes the same record, and the Kernel's refusal rows are what it responds to.

## 8. Open questions (for the author)

1. Is the structured `Statement` (section 3) the right abstract syntax, or is `ProgramFeature` meant to grow
   (`value` becoming structured)?
2. The section 5 mappings: `concept` as a Model, and `principle` as a gate checked by `holds` or `prove`. Which are right?
3. What language do `derive m = expr` and `when cond` use: Polars expressions, NLTK logic formulas, or something GDSL
   defines? This decides static checking of expressions.
4. Where does the TS GDSL interpreter live, and what does it interpret: the same `Program` record?
5. How does a `procedure` reach the Form ISA (`OperatorPattern` opcodes)?
6. `reflection` and the 7-moment table: is its semantics Kernel-side, Agent-side, or the Moment 7 meeting?
7. Slice 4 (the parser) stays last; the text syntax is a rendering of the record. Confirm.

## 9. Where Programs are stored: FormDB (Neo4j) and the Agent's IDE

**(author, speculative)** GDSL scripts define Forms, really Ontologies or Sciences. The Agent stores its Programs in
Neo4j, in what is called the FormDB, through the form repository in the Agent Logic package (`logic/src/repository/`,
2,826 lines, with a `neo4j-client.ts`). The Agent runs the IDE, supported by Neo4j. **(code)** `logic/doc/FORMDB-ARCHITECTURE.md`:
FormDB stores *Rational structure*: `FormShape` with `HAS_FIELD`, `HAS_LAYOUT`, `HAS_TAG` and so on as real nodes
and relationships; tags are separate `:FormTag` nodes; facets and signature are JSON blobs on the node. Its Entity is "a transcendental
appearance handle" (a `formId`, dialectical state, an operational interface) and "must not store the empirical record";
empirical particulars live in the Model layer (Prisma/Postgres), and FormDB keeps only references.

**(proposed)** What this adds to the design:

- **A Program is a graph; the record already is one.** A `Statement`'s `refs` are edges and its `clauses` are
  child nodes, so the Program record maps to FormDB nodes and relationships (`FROM`, `FOR`, `ON`, `HAS_CLAUSE`) as directly as it maps
  to two frames (a `statements` table and a `refs` edge table, the shape of our `Dag`). Static checking (section 4) runs
  on the record and needs no Neo4j; FormDB is where the Agent keeps, versions and edits Programs.
- **Two stores, two jobs.** FormDB is the *repository of Forms* (the library of Programs, the Agent's). `.frame/` holds the
  *instances* that running a Program produced (the Dataset's Frames, the Kernel's). Neither depends on the other.
- **They meet at one value: a fingerprint.** A Program has a content fingerprint over its canonical record (as a Taxonomy
  and a Corpus selection already do). FormDB stores a Program under it; a Frame stage records the Program fingerprint it
  began from, as part of its Beginning. A stage can then say which Form produced it, and FormDB can list the stages
  that came from a Form, with no coupling between the stores.
- **Name clash to avoid.** In the TS stack "Model" is the empirical data layer (Prisma/Postgres) and Form is the Rational
  structure; in the Rust Dataset "Model" is the Form side (`ModelSpec`, `MeaningSchema`). Two systems, one word, opposite
  sides. Any shared record must not use "Model" without saying which.

This also corrects an earlier reading of mine: the TS Entity's `values` is described in `FORMDB-ARCHITECTURE.md` as references and
derived metadata, not the data itself, so "Entity.values ~ annotation value" was too strong.

Open: whether FormDB versions a Program by its fingerprint or by a name and a revision (`ConceptRevision`-like), and
whether the Kernel ever reads FormDB directly or only receives Programs submitted by the Agent.

**The execution rule (author).** The Agent maintains only highly specialized stores: the FormDB, the FactStore, the
KnowledgeStore and so on. The Kernel **compiles** FormDB records into DataFrames, and everything is **executed in Rust
and Polars, never in TS or Neo4j**. TS and Neo4j are authoring and storage; the Kernel reads from them and does not
run logic in them. **(code)** The Kernel already sorts Program features into FactStore and KnowledgeStore
bindings by kind (`KernelDatasetApi::from_features`, `is_fact_store_candidate`, `is_knowledge_store_candidate`), so the
compile step already knows which store an artifact belongs to. **(proposed)** The compile step is therefore: FormDB
record (copied over TSJSON) to `Program` to `statements`, `refs` and `clauses` frames, then check and lower
(sections 4 and 5), all in Rust and Polars. No Cypher is run in the Dataset or Frame path.

## 10. Added open questions (from section 0)

8. How does the Kernel execute a Program graph: through the Form ISA, a Pregel computation, or a Procedure pipeline over the
   GraphStore? Is "executed as a graph" the order of evaluation (topological), message passing between nodes, or both?
9. Does the Program graph live in the same GraphStore as the data it works on (the World), or in its own?
10. Does the checker run as graph procedures (section 0) from the start, or first as the Polars/`Dag` version, with the graph
    version added when the Factory rewrite lands?

11. **Evidence.** The FormVM collects evidence as `FormVmEvidenceRef` (for example `dataset_artifact` with a
    `dataset://form-runs/<run>/<job>` reference). **(proposed)** A Frame instance (its End fingerprint) is the natural thing for such a
    reference to name, so a Form run's evidence is the Idea it produced. Confirm.
12. Should the linked operations stop being a sequence and become a graph (operations as nodes, dependencies as edges), so the
    FormVM executes the Program graph of section 0 directly?

## 12. Direction: the Kernel leads, the Agent Program Feature evolves (author)

**(author)** The roots are explicit: the **LogicFrame is the root of the Subject Frames** (`bf`, `mf`, `lf`), and the
**Form Server is the root of the Object Frames** (GraphFrame, TaskFrame). The new MetaFrame and LogicFrame are **not yet locked**.
We do not ape the Agent's Program Feature (the 18 kinds): we evolve it into what the Kernel design needs.

So the vocabulary should be derived from what the Kernel's two frames accept, not from the 18 kinds. **(code)** What they accept today:

| Frame | Input | Object |
|---|---|---|
| `mf` | the Model | `ModelSpec { id, kind, input, output, description }` |
| `mf` | its Form | `MeaningSchema` over a `Taxonomy` (sorts) and a `Signature` (appropriateness, `cons`): `Meaning::{Atoms, Number, Flag, Sort, Node}` |
| `mf` | Features and Marks | `FeatureMark { feature (an additive named expression), mark: Option<FeatStruct>, requirement: Required or Optional }`, with a seed essence |
| `mf` | the Plan | `Plan { source, steps }`, `Step::{Filter, Select, WithColumns, Item, Project, SelectWhere}` (control-plane steps are hints) |
| `lf` | the Corpus | Sources (witnessed by hash), Documents (`fileid`), Annotations (layer, span, annotator, guideline), the working text Dataset |
| `lf` | layer Forms | `LayerForm { layer, tagset (a Taxonomy), licensed sort, reading }` |
| `lf` | Language modules | `LanguageModule { id, kind, payload, provides and requires Ports, provenance }` |
| `lf` | formulas | `Formula` (a parsed first-order formula), proved from a layer |

Against the 18 kinds, **(reading)** the overlap is partial:

- Close: `Source` (Corpus Source), `Mark` (`FeatureMark`), `Judgment`, `Inference` and `Syllogism` (Formulas), `Query` (a Plan), `SpecificationBinding` (the Model identity).
- Kernel objects with no kind yet: the **Form** itself (Taxonomy and Signature), **layer Forms**, **Language modules**, **Plan steps**, and the
  **requirement** of a Mark.
- Kinds with no Kernel counterpart yet: `Reflection`, `Logogenesis`, `Principle`, `Condition`, `Observation` (their Kernel meaning is not defined).

**(proposed)** So the next step in this design is the construct table of section 4 *rebuilt from the Kernel side*: one
construct per object above, with refs and clauses taken from what `MetaFrame::build` and `LogicFrame::build` accept, then
a mapping from the 18 kinds to those constructs (some kinds merge, some are dropped, some stay as Agent-only), so the
Agent's Program Feature can be evolved to match. The table in section 4 should be read as the Agent-side starting point, not the target.


## Appendix B: a speculative sketch of the Oculus in GDSL (author asked for speculation)

**(speculative, proposed)** This is not a decision. It shows what the Subject path might look like, built from what the
Kernel already accepts (section 12) and from the program that `examples/dataset_logic_frame.rs` runs today. Note how every
reference is an edge: the Program is a graph.

### B.1 Surface text (the future rendering; slice 4)

```gdsl
program organon.curation;

corpus demo {                                   // lf: the Corpus
  document "doc/0" "the dog barks";
  document "doc/1" "a cat purrs";
}

form pos {                                      // a Taxonomy, the Form of a layer
  sort word;
  sort N DET V   below word;
  sort NN        below N;
  sort DT        below DET;
  sort VBZ       below V;
}

layer pos on demo {                             // an annotation layer, read under its Form
  form pos;  licensed word;  reading after '/';
  tag lookup { the:DT  a:DT  dog:NN  cat:NN  barks:VBZ  purrs:VBZ };
}

model curation : feature_model {                // mf: the Model
  feature chars := text.len_chars();            // an additive, named expression
  feature long  := chars > 12  mark [size='long']  optional;
  plan over demo;
}

module tagger : tagger from layer pos  provides pos;
module parser : parser                 requires pos;

formula all x.(NN(x) -> word(x))  on pos;       // proved from the layer, and checked against it
formula exists x.(N(x) & V(x))    on pos;

then model second {                             // the next stage: End becomes Beginning
  feature long2 := chars > 12;
}
```

### B.2 The graph it is

Nodes are statements (labelled by kind); edges are the references. This is what the checker walks and what is stored.

```text
corpus:demo <-on- layer:pos -form-> form:pos
model:curation -over-> corpus:demo
module:tagger -from-> layer:pos
module:parser -requires-> (provided by) module:tagger
formula:f1 -on-> layer:pos     formula:f2 -on-> layer:pos
model:second -then-> model:curation
```

### B.3 The IR as TSJSON (what the Agent sends, and what the Kernel receives)

```json
{
  "program": "organon.curation",
  "statements": [
    { "kind": "corpus", "name": "demo",
      "clauses": [ { "k": "document", "args": ["doc/0", "the dog barks"] },
                   { "k": "document", "args": ["doc/1", "a cat purrs"] } ] },
    { "kind": "form", "name": "pos",
      "clauses": [ { "k": "sort", "args": ["word"] },
                   { "k": "below", "args": ["N", "word"] }, { "k": "below", "args": ["NN", "N"] } ] },
    { "kind": "layer", "name": "pos",
      "refs": [ ["on", "demo"], ["form", "pos"] ],
      "clauses": [ { "k": "licensed", "args": ["word"] }, { "k": "reading", "args": ["after", "/"] },
                   { "k": "tag", "args": ["lookup", "the:DT", "dog:NN"] } ] },
    { "kind": "model", "name": "curation", "refs": [ ["over", "demo"] ],
      "clauses": [ { "k": "feature", "args": ["chars", "text.len_chars()"] },
                   { "k": "feature", "args": ["long", "chars > 12"], "mark": "[size='long']", "requirement": "optional" } ] },
    { "kind": "module", "name": "tagger", "refs": [ ["from", "pos"] ], "provides": ["pos"] },
    { "kind": "module", "name": "parser", "requires": ["pos"] },
    { "kind": "formula", "name": "f1", "refs": [ ["on", "pos"] ], "text": "all x.(NN(x) -> word(x))" }
  ]
}
```

### B.4 What the Kernel does with it (`GdsShell::submit`)

1. **Check** (graph constraints, section 4): every reference resolves, to the right kind, with no ring. Each statement is admitted
   or refused with a ground.
2. **Lower** (section 5), in dependency order, onto objects that already exist: `corpus` to `Corpus::from_texts`; `layer` to
   `LayerForm::new` and `annotate_tags`; `model` to `ModelSpec` plus `FeatureMark`s plus a `Plan`; `module` to `LanguageModule`;
   `formula` to `Formula`; the whole to `LogicFrame::build`, `admit_modules`, `ingest_formulas`, `prove_formulas`; `then` to `LogicFrame::then`.
3. **Return a receipt**: one row per statement, the verdicts the Agent responds to.

```text
statement          verdict   reason       ground
corpus:demo        admitted
form:pos           admitted
layer:pos          admitted
model:curation     admitted
module:tagger      admitted
module:parser      refused   unprovided   no admitted module provides `pos`        (if tagger were refused)
formula:f1         admitted                proved (resolution), true of the layer
formula:f2         admitted                not proved; false of the layer (no token is both N and V)
```

### B.5 What this sketch deliberately shows and leaves open

- **Shows:** each construct is something the Kernel already has; the example program is exactly what `dataset_logic_frame.rs` does
  in Rust; the receipt is the Kernel's judgment the Agent answers; the whole is a graph.
- **New kinds, relative to the 18:** `corpus`, `form`, `layer`, `model`, `feature` (with its mark), `module`, `formula`. Kernel-first; the
  Agent's kinds map onto them in section 12.
- **Open:** the expression language of `feature ... := expr` and `mark [..]` (Polars expressions and FeatStruct text here, only as a guess);
  whether `then` belongs in the language or in the TaskFrame/Shell Daemon that runs a Program repeatedly; how a `formula` is
  *asserted* (`on pos` says "of this layer") versus *proved*; and whether `tag lookup {...}` (data inside a Program) belongs here or
  in a Corpus the Program refers to.
