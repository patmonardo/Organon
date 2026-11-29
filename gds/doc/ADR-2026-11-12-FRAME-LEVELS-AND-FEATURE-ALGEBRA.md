# ADR: Frames as Levels, and a Feature-Based Algebra

- Date: 2026-11-12
- Status: Direction. Items marked *confirmed* were stated by the project owner;
  items marked *proposed* are the implementer's reading and need confirmation.
- Scope: `collections::dataset` module structure, the on-disk Frame folder, and
  where the algebra lives.
- Follows: `ADR-2026-11-11-DATAFRAME-BASE-DATASET-SUPER-CLIENT.md`.

2026-11-15 implementation update: the standalone `FeatureSpace` registry and
`FeatureView` wrapper were removed. References to their operations below record
the earlier design state; they are not current APIs. Feature admission remains
with Plan and MetaFrame.

## Vocabulary

Per the Oculus handoff, Sanskrit terms stay in documents; code uses engineering
names.

| Engineering | Term | Reading |
|---|---|---|
| Model | *āśraya*, basis | what the cognition depends on |
| Feature | *ālambana*, support | the object-support; the middle moment; the Law of contact (*sparśa*) |
| Plan | principle (*ākāra*, manner, *proposed*) | how the determination is taken up |
| the Triad `<Model, Feature, Plan>` | *jñāna*, the Concept | encloses Essential Being as Ground and Relation |
| a Frame | *vijñāna*, the Idea | the Concept united with its realization |

VAK 2.34 itself states basis, cognitive condition and manner as the three things
consciousness and its mental factors share, which is where the triple comes from.

## Feature in Kantian terms

*Confirmed.* A Feature is a Mark, a Ground of Cognition (the Oculus doctrine says
the same). The Model is its Basis, and the Feature is a Grounding built on that
Foundation, mediating Models and Plans. The whole is the Base:Essence:Principle
pattern with Singular, Particular and Universal (quantity) and modality
presupposed.

*Proposed correspondences, not yet built:*

- ~~Box 1's modalities echo Kant's marks (analytic and synthetic).~~ *Qualified 2026-11-13:
  not established.* `Modality` is a status computed by unifying a mark with the essence
  (a mark already entailed by the essence is `Necessary`; one that extends it is
  `Contingent`, or `Necessary` if required). Whether that corresponds to Kant's
  analytic/synthetic distinction between judgments is not claimed; the 2026-11-13 section
  below keeps the two apart.
- A Feature's quantity can be read from its Polars expression: *singular* when it
  is element-wise, *particular* when it is windowed (`over`), *universal* when it
  reduces to a scalar over the whole frame.

## Confirmed

- **Three Frames, one hidden folder.** A Dataset is a folder (a point, "dot"). One
  hidden `.frame/` holds `bf/`, `mf/` and `lf/`, each holding its triad:
  `bf` = `<GDSDataFrame, GDSLazyFrame, GDSPlan>`, `mf` = `<Model, Feature, Plan>`,
  `lf` = `<Corpus, Language, Logic>`. The lowered Polars plan lives in `bf/plan/`
  and our Plan in `mf/plan/`.
- **The Frames are Levels, vertically.** `bf`, `mf` and `lf` are three chained
  dyads, each End:Beginning, and together a triad of levels: `bf + mf = lf`.
  Base, Essence, Principle. LogicFrame is the DataFrame and the MetaFrame taken
  together, which `LogicFrame::with_materialization` already expresses.
- **`language`, not `lm`.** A language model is one member of `language`.
- **A Frame is a vijñāna that encloses jñāna** within an End:Beginning dyad. In
  code, the deferred `MetaFrame` is the Concept, `MetaFrameMaterialization` is
  the Idea, and `then` is End to Beginning.
- **The algebra is Feature-based.** All of the action belongs to the Feature, the
  middle moment of the middle Frame. It is where the Model meets what is
  presented.
- **The MetaFrame is not a member of `plan/`.** The enclosure of the triad does
  not belong inside one of its members. Done: it is now `dataset::meta_frame`.

## Proposed

1. **Polars `Expr` enters the system only through Features.** *Started:*
   `Plan::project(names)` and `Plan::select_where(feature)` (steps `Project` and
   `SelectWhere`) name columns and Features and carry no expression, and
   `Plan::is_feature_based()` says whether a Plan has any raw-expression step left
   (`filter`, `select`, `with_columns`, `item`). Both MetaFrame examples now use
   them. Not yet enforced: a MetaFrame still accepts raw-expression steps, so
   enforcement (a typed error) is the next decision. The Plan's steps
   name Features (`project(features)`, `select(feature predicate)`) and lowering
   resolves each to its expression. Then "no Plan step without a Feature that
   generated it" holds by construction; today it is only checked afterwards, by
   `lowered_polars_plan_carries_exactly_the_authored_expressions`. This also
   subsumes the open item "a Feature should be a named additive expression, not a
   Plan wrapper". The Oculus handoff already writes the algebra this way
   (`Project(features, P)`), and `FeatureSpace` already has the operations
   (`union`, `merge`, `keep`, `drop`, `rename`, `intersect`, `compose`,
   `pipeline`).
2. **Box 2 admission is the point of contact.** `lower_additive` takes the
   Model's mark, the frame's resolved schema and the realized column together and
   admits or refuses. That is the one place the three meet, so it is where the
   Feature algebra's laws should live.
3. **Model is the Ground and Plan is the Relation** (relational algebra), with
   Feature as the determinate middle. *Needs confirmation.*

## Model, Valuation, and the Persistent Model

*Confirmed:* a Model is a Schema plus a Valuation. The Schema is the Form
Determination, Faculty:Meaning pairs (a relation schema's attribute:domain pairs
in Codd's terms), and meaning projects itself into two extremes, a being and a
doing, where relating is a doing. The Feature is the Essential Relation, and the
Plan is both Model and Feature: it executes Features within the Model's Schema and
Valuation, so evaluation is `M |= F`. The Valuation takes the Basis and runs its
Essence as a doing; the function makes the own-character evident (VAK 1.12).

*Built:* the Schema on the Model. `model::appropriateness::MeaningSchema` is the
Form: the attributes a faculty licenses and the meanings each may hold. A mark is
appropriate when it embeds in the schema, and appropriateness is closed under taking
subgraphs. `MetaFrame::with_schema` gives a Model its schema, `PersistentModel`
carries it, and `then` inherits it (replace it with `with_schema`, deliberately).
Box 2 refuses a Feature whose mark is not appropriate (`ExecutionAction::
SkippedInappropriate`, `RefusalReason::Inappropriate`, image kind
`skipped-inappropriate`, constraint language `appropriateness`). The Form is checked
before the Essence, so a mark both inappropriate and contradictory is reported as
inappropriate.

*Built:* the doing half of the schema (being:doing). A schema has two extremes: the
beings (attributes and the meanings they may hold) and the doings (relations among
paths; relating is a doing). The first relation is `agree(left, right)`, NLTK Ch9
agreement, so a reentrancy is read as agreement. `check` refuses a mark whose
agreeing paths carry meanings that cannot be the same (`Inappropriate::Disagree`),
and `propagate` makes the relation do something: where one of two agreeing paths is
specified and the other is not, the other takes its meaning (constraint propagation,
as Oculus.md §5 has it). Each extreme constrains the other: the beings license which
doings are well-formed (`issues`: every relation path licensed, agreeing paths of the
same kind), and the doings determine beings.

*Box 1 under the Form.* A flaw this exposed: Box 1 was schema-unaware, so it folded
an inappropriate mark into the accumulated essence, and the marks after it, which
were appropriate, then conflicted and were stamped `Impossible`. Box 1 now takes the
schema (`prepare_model_in`): a mark the Form refuses is stamped `Unknown` and is not
unified, so it cannot poison what follows. `MetaFrame::with_schema` re-runs Box 1
under the Form (`MarkedFeature` keeps its `requirement` for this), so the order of
the builder calls does not matter. The Form is checked before the Essence at both
boxes.

*Built:* the Valuation as the Arthas. `MeaningSchema::realized_in(frame)` returns the
meanings a dataset actually realizes for the schema's closed-set attributes
(`RealizedMeanings`), a partial map, and `violations_of` says which the Form does not
license. `MetaFrameMaterialization::valuation()` and `valuation_violations()` expose
them. This sits beside the row-level `lab::valuation::Valuation` (a partial map from
Feature names to typed cells, a row, region or sub-frame), which is dtype-level.

The three refusal reasons are now the three moments of the Model: **inappropriate**
(the Form, what the faculty can disclose at all), **contradicts-essence** (the
Essence, what the doing has established), and **unrealizable** (the Valuation, what
the data can realize).

*Built:* the **Persistent Model** (the Return). Each stage records the essence its
doing *evidenced*: the seed unified with the marks of the Features that were
actually executed (`StageRecord::essence`, `MetaFrameMaterialization::persistent_model`).
`then` begins the next Model from it, so a later Feature that contradicts what an
earlier doing established is refused; `then_from` begins from a different essence.
Only what was executed returns. Box 1's accumulated essence also holds the marks of
Features that Box 2 then refused, but nothing evidenced those, so they do not
persist. `ModelEssence` now keeps its `seed`.

## Persistence: the `.frame/` folder (built)

`dataset::core::folder::FrameFolder` persists a Dataset as a point. One hidden
`.frame/` inside the dot holds the three Frames, each with its triad (`bf/` dataframe,
lazyframe, plan; `mf/` model, feature, plan, admission, image; `lf/` corpus, language,
logic) and `history/`, with a `frame.json` manifest. `lazyframe/` and all of `lf/` are
laid out but empty: there is nothing to persist for a LazyFrame, and the LogicFrame is
not built.

`write_stage(&materialization)` writes one stage across the Frames: the appearance
(Parquet), the lowered Polars plan (versioned bytes, plus authored and optimized
explain text), the Model (spec, Form, evidenced essence as text), the Features with
their status, the Plan's steps, the refusals (Parquet) and the Box 3 image (JSON). The
stage's record in `history/` is written last, so a stage exists when its record does.

The End:Beginning dyad is stated as fingerprints (`GDSDataFrame::fingerprint`, SHA-256
over column names, dtypes and every value in row order, independent of storage). A
record's `end` is the fingerprint of the appearance it concluded and its `beginning`
is the fingerprint of the source it started from (`StageRecord::beginning`, `end`).
A stage that does not begin where the last one ended is refused on write
(`FrameFolderError::Chain`), and `verify` also checks the numbering, the files, and
that each appearance still has its recorded fingerprint (`Tampered`). In memory,
`history_is_continuous` states the same.

The Persistent Model survives the process: `resume` reads back the last stage's Model
(Form and essence) and appearance, and `Resumed::then` begins the next stage from
them, so an essence and a Form one process established constrain the next. There is no
persistent bearer, only the link: the fingerprints and what they carry.

### The Restored Plan

A Feature's expression persists only inside the lowered plan, and only if the Feature
was *executed*: a refused Feature is not in the plan, so it leaves no seed. That is the
alaya image in the project's reading: the stored seeds condition the next stage's
name and form (nama-rupa) and faculty:meaning pair (ayatana).

`FrameFolder::restored(stage)` recovers a stage as something that can run again. Each
executed Feature comes back by name from the plan (`GDSPlan::added_columns`, the
expression with its alias stripped), with the mark it carried and its requirement, and
the Model comes back with its Form and its own seed. A Feature-based Plan is only names,
so its steps (`Project`, `SelectWhere`) are persisted completely in `mf/plan/*.json`;
a raw-expression step is recorded by its kind only, and such a Plan is refused
(`PlanNotRestorable`), not silently half-restored.

- `Resumed::restore(source)` runs the last stage's Features and Plan over new data
  under the Persistent Model (begun from the evidenced essence, carrying the Form).
- `FrameFolder::replay(source)` runs the whole stream again, each stage over the
  previous stage's new appearance. Over the original source it reproduces every
  stage's Beginning and End fingerprints; over a new source it is the Restored Plan
  applied to new data. It reproduces what was *evidenced*, not what was refused. A
  stage run in Preview mode is refused.

The Type, Feature, Model, Execution machine beneath is what makes this a Plan restored,
not a script replayed: the Form checks the restored marks, the essence constrains
them, and admission refuses what no longer fits the new data.

Not built: a `LogicFrame` record in `lf/`; persisting the original source (only its
fingerprint is recorded, so replay over the original needs the caller to supply it);
restoring a Feature whose expression is not a `with_columns` alias; content-addressing
the files; and migrating the older visible seven-fold `DatasetWorkspace` layout.

## The Feature dependency DAG (the doing as an order)

A Feature adds columns and reads columns. When it reads a column another Feature adds it
is below that Feature, and the dependencies form a `Dag` (`model::dependency`), the same
shape as the Model's type hierarchy (`core::taxonomy`): the Model's DAG is the being,
the Feature DAG the doing.

- **Order.** Features run providers first, whatever order they were written in; at each
  step the earliest-written Feature whose providers have run goes next, so a Feature moves
  only as far as it must. The receipts keep the written order. `layers()` says which
  Features are independent.
- **A ring is an error** when the MetaFrame is built (`MetaFrameError::CyclicFeatures`,
  with the cycle's path). Box 2 called directly falls back to the written order and the
  ring fails to resolve.
- **Refusal propagates.** A Feature whose provider was not admitted, and whose column is
  therefore absent, is skipped as `ExecutionAction::SkippedDependency` and refused as
  `RefusalReason::DependsOnRefused` ("depends-on-refused"), with a ground that names the
  provider and why it was not admitted, step by step. A column the source has, or another
  provider supplied, is not blocked.
- **Impact before running.** `downstream(feature)` is the closure of the dependencies:
  what is lost if the Feature is refused.
- **Persisted.** `mf/feature/NNNN.dependencies.parquet` is the DAG as a `(node, above)`
  table; `FrameFolder::read_dependencies` returns the `Dag`.

**Typed edges** (the Model constrains the Feature DAG). When the Form licenses a column as a
sort or a closed set of atoms, a dependency on it is typed by the two marks: the provider's
mark about the column is its *promise*, the reader's its *requirement*. The edge is well
typed when the promised sort is at or below the required one (atoms: equal), ill typed
otherwise, untyped when the Form or either mark is silent (`MeaningSchema::type_edge`,
`MetaFrame::typed_dependencies`). Box 2 refuses an ill-typed reader as
`SkippedIllTyped` / `ill-typed-dependency` ("reads `pos` as `NNP`, but `pos` provides only
`N`"), after the Form and the Essence and after a refused provider has blocked it; the
provider stays admitted. The reciprocity runs back: `MetaFrameMaterialization::broken_promises`
holds the data to each admitted provider's promise (values not at or below the promised sort),
so the DAG is checked statically against the Form and then dynamically by the Valuation. A mark
the essence makes Necessary is enforced as a filter on the column instead (the row is dropped),
so only Contingent promises can be broken.

Not built: persisting the edge types next to the dependency table, and an incremental closure
for admitting one Feature at a time.

## The Corpus under a Form (Corpus as the Model's Valuation)

Oculus aligns Model with Corpus (§6.5): the rational Model tier and its empirical body. In
code the seam is `corpus::layer`. An annotation **layer** is a Model at work: its faculty is
the annotator, the meanings it can disclose are its tagset. `LayerForm` writes that Form as a
`Taxonomy` and the sort the layer licenses, and `Corpus::layer_valuation(&form)` reads the
layer's annotations as the Valuation of the Form, reusing `MeaningSchema` (`realized_in`,
`violations_of`, `reflect`) rather than a second notion of a tagset.

- **Admission with reasons.** An annotation whose value (read as a sort: the whole value, or
  after a separator, `the/DT`) is not in the tagset, or not at or below the licensed sort, is
  refused with its ground as a row (document, span, value, ground); nothing is dropped.
- **The Form is the guideline.** `LayerForm::guideline_version()` is `<layer>@<fingerprint>`; an
  annotation made under another tagset (or none pinned) is *stale* to the Form.
- **Hierarchical statistics.** `rolled_up()` counts at every level up to the licensed sort,
  once each, through the closure table and a `group_by`; `reflection()` is the sorts the data
  supports at every level.

Found on the way: `Corpus::read_text_column` and `document_hashes` read strings through
`AnyValue`'s `Display`, which wraps a string in quotes. Every text was one character longer than
the document's own, every annotation span was shifted by one, and a lookup tagger never saw the
first or last token of a document as the word. Fixed (they read the strings), with a regression
test that every token span indexes the document's own text. Annotations written before this fix
carry spans one too high.

Not built: documents produced by a Model (a segmenter's sentences as Documents with their parent
span as provenance), inter-annotator agreement weighted by the Taxonomy's distance, a layer Form
persisted in `.frame/lf/corpus`, and layers whose Form is a Signature (trees, relations).

### Corpus persistence and the Corpus vocabulary

`FrameFolder::write_corpus(stage, &corpus, &layers)` persists a Corpus *with a stage* in
`lf/corpus`: `NNNN.sources`, `.documents`, `.annotations` and `.text` as Parquet, and
`NNNN.layers.json`, each layer's Form as a `LayerFormRecord` (tagset by value, licensed sort,
reading, and the guideline it was pinned as). *(Superseded 2026-11-13: the layer Forms are now the frames `layer_forms`
and `layer_tagsets` of `corpus::frames::CorpusFrames`; there is no JSON under `.frame/lf/corpus`.)* `read_corpus` and `read_layer_forms` return them;
a stored Form whose tagset no longer gives its pin is refused, and `verify` checks it.
`examples/dataset_lf_corpus_curation.rs` (workbench track `ds-corpus-curation`) runs the whole chain:
folder Corpus, a tag layer whose refused annotation carries its ground, a stage served by a Model
with the Corpus written alongside, resume in a new process, and the curator's decision (a refused
tag becomes a sort: judged as a `Compatibility`, a new guideline version, old annotations stale
by version only) written as the next stage.

The words, as the code uses them: a **Source** is the witness, immutable bytes named by content
hash; a **Document** is a place (`fileid`) over a Source; an **Annotation** is an observation on a
Document span, with provenance (layer, annotator, guideline, derivation); an **Artifact**
(`CorpusArtifact`) is something a Model or Agent *produced* that the Corpus holds as evidence, with
mediator provenance. What an Agent receives is a Source; what it submits is an Annotation (its
annotator identity in the provenance) or an Artifact. The Corpus is the Model's served body, and
the layer is the unit of curation.

## The kernel as the Agent's Mind: proposals and compatibility

The Rust crate is the **determinative** logic (admit, refuse with a ground, entail); the Agent
(TS) is **reflective**: where the Concept lacks a Mark it invokes, crafts a Mark, and that proposal
re-enters the same determinative check. So the kernel must be able to answer, for the Mind about
itself, *what would this Mark change about me?* without changing anything.

- **`Compatibility`** is the verdict on the marks and annotations made under the older Form:
  `Identical`; `Conservative` (only new things added; nothing among the old sorts changed);
  `Widening` (nothing admitted is now refused, but some old sorts relate more: a pair that
  clashed now unifies); `Breaking` (a sort removed, a subsumption lost, a unification that gives
  another sort or none, a restriction narrowed, an agreement or constraint added).
- **Taxonomy:** `diff(&newer)` (sorts added and removed, subsumptions and unifications gained,
  lost and changed, over the sorts the two share; the unification part is a comparison of the two
  unify tables); `extended_with(edges)` is a checked dry run that returns the extended Taxonomy and
  its diff, or the refusal with `repair_edges`; `extended_with_repairs` / `from_edges_repaired`
  add the joins a proposal needs until it is bounded complete and report which. (A repair now
  reuses an existing join of the same name instead of looping.)
- **Signature:** `diff` over appropriateness, value restrictions (widened or narrowed against
  the newer hierarchy) and constraints.
- **Model Form:** `MeaningSchema::diff` (attributes, atoms, licensed sorts, agreements,
  hierarchy); `MetaFrame::propose_form(&newer)` also reports which Features' marks would stop
  being appropriate. Asking changes nothing; `with_schema` is the accepting.
- **Layer Form:** `LayerForm::extended_with` and `compatibility_with`, and
  `LayerValuation::stale_but_conformant`: annotations made under an older guideline are *stale*
  (a new fingerprint) but, when the new Form is a non-breaking extension and accepts all of them,
  they mean what they meant.

Not built: recording the invocation as a stage in `.frame/` history (who proposed what, the
verdict, the new fingerprint), a stable JSON/Arrow protocol for the verdicts, and a Signature
`extended_with`.

## Staged plan

1. Separate the MetaFrame from `plan/`. **Done.**
2. Feature algebra. *Re-scoped:* the algebra's vocabulary first (Feature-based
   Plan steps: started), then enforcement in `MetaFrame`, then Feature's internal
   representation (dropping the Plan wrapper), which changes no user.
3. `.frame/` writer: the layout above, a `frame.json` manifest, and one record per
   stage whose Beginning fingerprint equals the previous stage's End fingerprint,
   checked on read. **Done** (see Persistence).
4. LogicFrame as `bf + mf`: its record composes the other two.
5. Vocabulary pass: `<Corpus, Language, Logic>` and Basis/Support/Principle in the
   docs, without editing the doctrine files unasked.

## Open

- Does Plan keep Join, Union and Difference as relational operators over
  MetaFrames, or do they become operations on Features?
- Does each stage's `bf` End equal its `mf` Beginning, and `mf` End equal `lf`
  Beginning, or is the End:Beginning only between stages of one Frame?

## Base Frame (`bf`), 2026-11-12

The first Frame is the **Base Frame**, `bf`, not `df`: `df` was both the level and the everyday name of a Polars
DataFrame, which is how the Dyad came to default to `Dataset`. So `bf + mf = lf`, the module is
`dataset::base_frame` (the DSL surface that used to be `data_frame`), and the folder is `.frame/bf/`. The Base
is a value, `BaseFrame`, the triad `<GDSDataFrame, GDSLazyFrame, GDSPlan>`: the appearance, the Features'
deferred computation of the source, and the lowered plan. The MetaFrame lowers onto it, `FrameFolder` persists
its three members (`bf/lazyframe/` is no longer empty) and reads it back whole, and it is the appearance of the
LogicFrame's Dyad. Decision: no backward compatibility (no migration, aliases or manifest bump); a `.frame/`
written with `df/` is regenerated. Earlier sections of this ADR say `df`; read them as `bf`.

## Consequence (stage 3 of the Logic plan), 2026-11-12

The Logic judges two ways about a Corpus layer, and keeps them apart. *Truth of the Corpus* is satisfaction in
the first-order model the layer gives (tokens, sorts as predicates closed under the tagset): empirical adequacy.
*Consequence* is what follows from the layer's facts and the tagset as axioms, by a prover: conceptual validity.
A `ProofTrace` records the second with its premises fingerprinted, so it can be replayed and found stale; it is
part of the `lf` End and `verify` replays it. Typed feature logic keeps its own decision (`Description::entails`
under a Signature module); the two logics are not merged. A defect found in the native resolution prover (an
unsound Skolem constant) was fixed with the stage; see LOGIC-REWRITE-PLAN, "Stage 3, as built".

## 2026-11-13: statements about Model, Feature and Essence (provisional)

Status: **provisional.** A working record, not doctrine and not a queue of decisions. The architecture is the author's, articulated together
with the implementer; what follows are things to state level by level, and nothing here picks between readings. Quotes are the author's words, in
the order said. Mappings are the implementer's and are marked as such.

### Said

- Feature: "Features aren't Dumb. they are simply Strings of Words. Sentences." "Marks are just strings of words. paths of dharma." "that is
  *JUDGMENT* not a CONCEPT" (of "that is a barking dog" and "that is a small barking dog").
- Model and Feature: "the Model does carry Meaning"; "the Form of the Model ... supplies the Artha to a Feature"; "Model is the Rupa, and the
  Features is the Essence which is the Model's Dharma"; "the Feature is really the focus of Algebra"; "Model and Feature dont know about Plans ...
  a Plan is a Modeled Feature".
- Essence: "Essences are Paths that are really extracting the Meanings from Concepts in a particular 'configuration'. that is the Nothingness of
  Essence." "an Essence is composed of the Concepts contained within it".
- Form: "Form Determination ... is involved in whether something Comes into Existence or not. It is an Essential Predicate"; "Form is really a
  carrier of Process which is Necessity". "Meaning belongs to Rupa ... Indriya -> Artha"; the Indriya is "a Wheel"; "Causes and Conditions are
  its outer moment of the semi-cycle. this produces Meaning"; a Fact is "a complex wheel of causes and conditions which control Facticity".
  "Predictive reflection plays at that nexus ... Ordinary Reflective Relations ... not Absolute Relation."
- Second opinion: "Essence is really the MetaFrame ... it determinates itself as Ground. that is then the Form. so we have two levels of Essence.
  Essence as MetaFrame and Essence as Feature and Model is really the Concept."

### Terms whose level is not yet stated

The same word is used in more than one place, possibly at different levels. No conflict is claimed: a conflict needs each use's level stated first.
To fill in together.

| Term | Used for | Level |
|---|---|---|
| Concept | the Model ("Model is really the Concept"); the triad `<Model, Feature, Plan>` (the Vocabulary table above, *jñāna*); the sorts of a hierarchy; the Concept of a Frame (`frames.rs`) | not yet stated |
| Essence | the MetaFrame; the Feature ("two levels of Essence"); the marks unified into `ModelEssence`; the Hegelian Essence that determines itself as Ground | not yet stated |
| Form | the Schema (`MeaningSchema`, called "the Form" in code); the Form Determination (admission, `Modality`); the Model "as Form/Base" | not yet stated |
| Meaning | the faculty's "Sights and Sounds" (Rupa; Indriya to Artha); `Meaning`/`MeaningSchema`/`RealizedMeanings` in code | not yet stated |

What the sections above already say, for reference: the Model is the basis (*āśraya*) and the Feature the support (*ālambana*); a Feature is a Mark;
the algebra is Feature-based; the Schema is the Form Determination; the Plan comes after the Feature; and staged-plan item 2, "Feature's
internal representation (dropping the Plan wrapper)", is close to "Model and Feature dont know about Plans".

### Kant, and the Necessary/Contingent modality: two different things

Kant (from memory; check the pages). A6-7/B10: an *analytic* judgment is one whose predicate is contained in the subject concept; a *synthetic*
one adds a predicate not contained in it. A68/B93: a judgment is the mediate cognition of an object. A70/B95: the modality of judgments
(problematic, assertoric, apodictic) is a further, separate division.

The code. `Modality` (`Necessary`, `Contingent`, `Possible`, `Impossible`, `Unknown`) is a Rust enum stamped on a Feature by `prepare_model`,
from unifying the Feature's mark with the essence accumulated so far, and from whether the mark is required. It says what box 2 may execute.

Kept apart: the earlier "Proposed correspondences" above suggest an echo between the two; whether they correspond is not established here, and
this section does not say they do. Analytic/synthetic is a distinction among judgments by what the predicate adds; `Modality` is a status computed
by unification. (A mark already entailed by the essence being stamped `Necessary` is a property of that computation, not a claim about Kant.)

### Worked example: what the test executes, and our reading of it

`model::builder::tests::a_barking_dog_and_a_small_barking_dog_are_two_judgments_under_one_form` (run: `cargo test --lib model::builder`).

*What it executes:*

- `subsumes_featstruct` and `unify_featstruct` on `[kind='dog', sound='bark']` and `[kind='dog', sound='bark', size='small']`: the first subsumes
  the second, not the reverse, and unifying them gives the second;
- the Form's admission (`admits`, `check`) of each: with `size` licensed both are admitted; without it the second is refused as
  `Unlicensed { path: "size" }`;
- subsumption in the Taxonomy (`animal` subsumes `dog`; `noise` does not).

*Our interpretation of that fixture (not executed, not asserted by the test):* the two marks as judgments rather than concepts; the Form supplying
the Artha; the sorts as Concepts, with containment in the hierarchy and not in either mark.

### What the code does against these statements (found, not changed)

- `Feature` holds a `Plan` (`feature/core.rs`, `plan: Plan`; `Feature::additive` builds one), and `Plan` is named in `feature/mediator.rs`,
  `feature/role.rs` and seven `model/` files. This is the item the author names ("Model and Feature dont know about Plans"). Layer violations
  were set aside for now.
- `model/algebra.rs` and `model/formed.rs` were built on 2026-11-13 before this ADR was re-read: a relational algebra over tables (join, group,
  keep, show), the Form as the norm, a derived Form for each result. The Feature algebra here (`FeatureSpace`: `union`, `merge`, `keep`, `drop`,
  `rename`, `intersect`, `compose`, `pipeline`) is a different set of operations. They may be distinct operations of the same system; their
  relationship is **left open**, and this section does not say that one answers the Open question below about Plan's Join, Union and Difference.

### To articulate

Not decisions waiting on one person; statements to make, level by level, as the architecture is read and spoken: the level at which each of Concept,
Essence, Form and Meaning is used (table above); the word for what `MeaningSchema` is, given that its name mixes terms; how table operations and
Feature operations relate within the system; and what the Feature is once it does not hold a Plan.

### One Feature as a Judgment through the MetaFrame client path (provisional slice, 2026-11-13)

`examples/dataset_mf_feature_judgment.rs` (run: `cargo run -p gds --example dataset_mf_feature_judgment`). It uses only the existing path (`MetaFrame::build`,
`with_schema`, `materialize`, then the admission and the appearance) and changes no `Feature` or `Plan` code. The one library addition is
`FormBuilder::move_sort` (a branch reclassified, judged by the Taxonomy's diff), and `FormJudgment` now carries that diff.

*What it executes.* A Model (spec, essence seed `[kind='animal']`, a Form whose `kind` holds a sort of `thing`) and a DataFrame of five things.
Each Feature adds a boolean column for "kind is <sort>" (built from the hierarchy as it stands) and carries the mark `[kind='<sort>']`. The
admission gives `is_mammal` admitted, and `is_fish` and `is_plant` refused with grounds. The Plan, `select_where(is_fish)` then `project`, keeps two
rows. Then `whale` is moved from `fish` to `mammal` (`Compatibility::Breaking`; `fish` no longer subsumes `whale`, `mammal` now does);
`MetaFrame::propose_form` is asked first (no mark stops being appropriate); the same Feature and Plan, rebuilt under the revised hierarchy, keep one row.

*Not the barking dog.* The Form relates no `dog` to `bark` (two attributes, no relation); what it relates is subsumption, so the judgments are
about `mammal` and `fish`.

*Found.* (1) The Model's essence accumulates marks by unification, in order: `is_mammal`'s `[kind='mammal']` narrowed the seed, so the sibling
`[kind='fish']` is refused as `contradicts-essence` in the same Model. Which judgment claims the attribute first decides what later ones may say.
(2) The extension of a judgment follows the hierarchy only because the example rebuilds the Feature's Polars expression from the Form; the `Feature` itself
bakes in the descendants it was given, so an old Feature does not follow a branch that moved. Whether a Feature should be a name and a mark whose
extension is derived at admission from the Form is a question for the Feature articulation, not settled by this slice. (3) "Model larger than Form"
is drawn here only by which edits are made (the constraint cannot be dropped while `kind` licenses it; branches can be moved); the code has no separate
type for the branches, since the Form holds the Taxonomy. (4) The Plan here expresses selection by a judgment (`select_where`); it does not derive
one judgment from another (`dog` under `mammal` is not used as an inference step by the Plan).

*Left available and untouched:* `FormedFrame` table operations (`model/formed.rs`, `model/algebra.rs`) and `FeatureSpace` operations. How they meet is open.

*Correction and follow-up (same day).* An earlier line in the example said "nothing about the Feature changed"; the Feature **was rebuilt** from the revised
hierarchy (an old Feature object keeps its old extension), and the example now says so. The `is_plant` comment wrongly said the Form does not license
it; the Form licenses it, and it contradicts the animal seed. The central result is **order dependence**: it is now an executable diagnostic
(`meta_frame::meta::tests::diagnostic_sibling_judgments_of_one_attribute_conflict_by_listing_order`), `Taxonomy::cases_changed` says, in two separate senses (possible
meaning under the Form, and the answer over the values present: kind labels, not rows), which judgments a branch change affects, and `JUDGMENT-SUBJECT-AND-SCOPE.md` sketches subject and scope from that case (provisional, nothing implemented).

*First slice of subject (same day).* `Subject::{Model, Row}` on `FeatureMark`; row judgments are admitted in either order and evaluated against the data
with grounds (`MetaFrameMaterialization::judgments`), including conflicts between incompatible judgments both true of one row. The diagnostic test still
records the default (`Subject::Model`) accumulation. Details and limits (subject not persisted, rows are positions, two subjects only):
`JUDGMENT-SUBJECT-AND-SCOPE.md`.

*Two gates before inference (same day).* (1) The seed's force is now explicit, `SeedForce::{Axiom, Focus}`: whether the seed holds of every row (a row outside it
challenges the Model; a question that contradicts it is refused) or only names what the Model is about (a row outside it is outside the domain; the question is
asked). `judgments().seed` reports the rows outside it and a stated verdict; the oak row is the example. The default, `Axiom`, is provisional. (2) The subject
of a mark and the force of the seed are stored in the `mf/feature` and `mf/model` frames and restored, so a saved row judgment is not turned back into a Model
assertion. A bounded Plan inference (`dog => mammal`) is now built and checked against an admitted row judgment and the Form; see `JUDGMENT-SUBJECT-AND-SCOPE.md` for its exact scope.

*The Axiom's scope (same day).* The seed is checked against the Model's **input** (the source, before the Plan) and recorded on the stage, so a Plan cannot make a
counterexample disappear from the Model's record by filtering the row or dropping the column; the appearance is reported separately, with a `hidden_by_plan`
note. A null or missing tested value is **unknown, with a ground**, not a pass. `Axiom` stays a provisional default. In `Preview` the standing is over the preview rows only, and says so. The standing is now stored in `mf/model` with the evidence it was made over (full or preview, and the fingerprint of the rows seen), read back checked, and verified by `FrameFolder::verify` against the stage's Beginning and by `verify_input_standing` against a supplied source. `hidden_by_plan` is a count comparison.
