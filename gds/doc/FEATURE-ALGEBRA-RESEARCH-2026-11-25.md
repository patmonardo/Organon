# Feature Algebra: sources for the MetaLanguage process

Date: 2026-11-25. Status: research and proposed direction, not an accepted API.
No runtime changes accompany this note.

Layer: Kernel composition, with Language interpretation and Logic judgments kept
explicit. Target: conceptual validity and rationale coherence, tested against
empirical execution. ML here means the project's MetaLanguage; it includes more
than numerical machine-learning features.

## Recommendation

Borrow **named program composition from AHEAD**, **typed primitive construction
from Featuretools**, and **structural information ordering from NLTK's feature
structures**. Use Polars' actual expression contexts to constrain executable
laws. Study provenance semirings for evidence dependencies as a further layer.

These give different operations with different meanings. Sequencing two
computations, unifying two structures, and judging an observed result should
have separately stated contracts.

## The source map

| Source | Useful borrowing | Boundary |
|---|---|---|
| Batory, Sarvela, Rauschmayer: [Scaling Step-Wise Refinement](https://www.cs.utexas.edu/~schwartz/ATS/fopdocs/AHEAD-Theory.pdf) | Named features as composable refinements; constrained construction of programs | AHEAD concerns software product lines and program/artifact construction. Our current Steps describe data operations. This is an adaptation. |
| Batory: [Feature-Oriented Programming and the AHEAD Tool Suite](https://www.cs.utexas.edu/ftp/predator/ATS-ICSE2004.pdf) | A compact account connecting feature composition, DSLs, and generated applications | Borrow the account of modular increments before considering its tool suite or artifact hierarchy. |
| Featuretools: [feature primitives](https://docs.featuretools.com/en/latest/getting_started/primitives.html) | Typed computational primitives, including transforms and aggregations, that can be stacked | Compatible computational types do not establish our Model's semantic appropriateness. |
| Featuretools: [DFS API](https://docs.featuretools.com/en/latest/generated/featuretools.dfs.html) | Bound proposals by depth, paths, allowed inputs, seed features and temporal cutoff | Candidate generation does not decide admission or interpretation. |
| NLTK: [feature structures, subsumption and unification](https://www.nltk.org/book/ch09.html) | Partial information ordered by subsumption; compatible information combined by unification, retaining reentrance | These are structural-information operations, distinct from execution order. Ordinary NLTK feature structures do not supply all typed appropriateness rules. |
| [Control.Arrow](https://hackage.haskell.org/package/base/docs/Control-Arrow.html) | Identity, sequential composition, and shared-input pairing as distinct combinators | Pairing does not automatically justify parallel execution or reordering effects. We need no Haskell runtime to borrow the distinction. |
| Apache Calcite: [relational algebra](https://calcite.apache.org/docs/algebra.html) | Explicit operator trees, field references and output schemas | Keep operator rewrites conditional on their semantics; importing another planner is unnecessary for this investigation. |
| Karvounarakis and Green: [Semiring-Annotated Data: Queries and Provenance](https://www.sigmodrecord.org/publications/sigmodRecord/1209/03.principles.karvounarakis.pdf) | Distinguish alternative derivations from joint witness dependencies | The basic setting is positive relational algebra. Negation, difference and aggregation need further treatment; provenance does not establish truth. |

## What already exists here

The current code contains several pieces of the future algebra:

- [`Feature::chain`](../src/collections/dataset/feature/component.rs) concatenates
  operations. Features have names and optional identities, while Plan retains
  admission, dependency ordering and execution responsibility.
- [`FeatureDependencies`](../src/collections/dataset/plan/dependency.rs) extracts
  column dependencies, detects cycles and supplies typed dependency judgments.
- [`FeatStruct`](../src/collections/dataset/feature/featstruct.rs) already has
  unification, variable handling, reentrance and subsumption operations.
- [`MeaningSchema`](../src/collections/dataset/model/concept.rs) supplies
  [appropriateness judgments](../src/collections/dataset/model/judgment.rs)
  and [sort unification and agreement propagation](../src/collections/dataset/model/syllogism.rs).
- [`JudgmentInput` and preparation](../src/collections/dataset/plan/prep.rs)
  retain subject, structure, modality, requirement and provenance. Model-level
  assertions and row-level judgments are handled differently.
- [`JudgmentWarrant`](../src/collections/dataset/plan/judgment.rs) keeps admission,
  observed agreement and Model standing distinct.
- [`FormedFrame` algebra](../src/collections/dataset/model/algebra.rs) demonstrates
  a useful pattern: derive a result Form, execute through Polars, then check the
  result against the derived Form. This remains Model-owned relational algebra.

We should specify and connect these authorities before introducing replacements.
The historical [Feature Algebra ADR](ADR-2026-11-12-FRAME-LEVELS-AND-FEATURE-ALGEBRA.md)
contains earlier proposals; its claims must be checked against current code.

## An operational slice to specify first

Proposed description of an executable Feature operation:

```text
required view/domain -> produced view/domain
  required fields and produced bindings
  row identity, alignment and cardinality behavior
  null/error policy
  purity, fitted-state dependence or external effects
```

This is semantic metadata to define, not an instruction to add a new Rust type
with all these fields immediately. Polars' resolved schema can provide part of
the check; it cannot supply every domain meaning.

Start with row-preserving enrichment. Keep row filtering, projection and
grouping visibly associated with the existing Plan/relational operations until
their broader Feature contracts are specified.

Three initial operations are enough to expose important decisions:

| Proposed operation | Meaning | Conditions to specify |
|---|---|---|
| `identity` | Preserve the input computational view | Computational identity versus definition/receipt identity |
| `then(f, g)` | Apply `g` to the view enriched by `f` | Compatible inputs, names, domains, nulls and effects |
| `together(f, g)` | Obtain both enrichments from the same input domain | Separate outputs, compatible row identity/alignment, no hidden dependency |

Illustrative notation, **not implemented syntax**:

```text
chars = Feature(text -> chars, length_chars)
lower = Feature(text -> lower, lowercase)
long  = Feature(chars -> long, greater_than(7))

both  = together(chars, lower)
later = then(chars, long)
```

`both` reads the same Document rows twice and could be lowered as one suitable
expression context. `later` needs the `chars` binding produced by its first
operation. Equal result lengths alone would not establish that independently
computed outputs refer to the same Documents.

Polars explicitly gives expressions meaning through contexts such as `select`,
`with_columns`, `filter` and grouping; independent expressions in one context
do not create sequential alias dependencies. Context and cardinality therefore
belong in our contract. Today's official guide includes Rust examples; that does
not establish what the documentation was like when this project began. Our
design question concerns the client experience and semantics we want to provide.
[Polars expressions and contexts](https://docs.pola.rs/user-guide/concepts/expressions-and-contexts/)

## Laws need an equality relation

For admitted, suitably pure operations, we can investigate:

```text
identity ; f  ~=compute  f
f ; identity  ~=compute  f
(f ; g) ; h   ~=compute  f ; (g ; h)
```

`~=compute` must state what is observed: values, schema, row identity/order,
nulls, errors and environmental inputs. It is not automatically Rust structural
equality, a shared FeatureId, or identical execution history.

Current `chain` clears identity. Thus an empty chain is not already an identity
for the complete Feature record. We can investigate a computational law without
discarding the identity/provenance distinction.

Conditional reordering of enrichment needs more than independent column names:

```text
writes(f) intersect writes(g) = empty
reads(f)  intersect writes(g) = empty
reads(g)  intersect writes(f) = empty
```

Additionally, row domains and ordering must agree, effects must permit the
change, and operations must be total on the admitted inputs or have a suitable
error-equivalence contract. These are obligations for a law, not permission to
install rewrites today.

## Structural combination has a separate contract

NLTK supplies a useful information-order vocabulary. Under its convention,
`a subsumes b` means that `b` contains at least the information in `a`.
Compatible structures can unify; incompatible values can cause failure.
Our Model's Form additionally governs sorts and appropriateness.

Candidate operations to investigate are:

```text
unify_under(form, a, b)
subsumes_under(form, a, b)
close_under(form, a)
```

Two current limits matter before assigning general laws:

1. `subsumes_featstruct` compares a unification result with the right operand
   using representational equality. Variable and reentrance naming need an
   explicit equivalence policy before claiming an information-order algebra.
2. `MeaningSchema::propagate` currently performs at most eight sweeps and returns
   its current result even when the final sweep changed it. Preparation does not
   automatically invoke that propagation as a closure operation. General
   convergence and idempotence are therefore unestablished.

Those findings are specification obligations, not runtime changes made by this
research. Unification success also does not establish observed truth or logical
consequence.

## What Featuretools and provenance could add later

Featuretools suggests a bounded proposal process over typed primitives. We could
offer a small set of permitted transformations, seed expressions and relationship
paths, then let Model constraints and Plan admission judge candidates. A numeric
aggregation that type-checks might still use the wrong Document domain or be
semantically inappropriate. Generation and admission need separate receipts.

Semiring provenance suggests another algebra for evidence: alternatives use
addition; joint dependencies use multiplication. For example, `a*b + c` records
one route using both witnesses `a` and `b`, and another using `c`. It does not
justify adding numerical Feature values or certify the witnesses. Supporting
filter negation, aggregates or proofs would require their own semantics.

## First experiment

Use one small witnessed Corpus and keep the accepted input domain fixed.

1. Author `chars`, `lower` and `long` as above; show their required and produced
   bindings and the proposed sequential/shared-input compositions.
2. Let Plan order and execute them, then show the real Polars plan and results.
3. Include one name collision and one domain mismatch, retaining their refusal
   grounds rather than silently repairing them.
4. Show an aggregate proposal as a distinct grain-changing operation. Do not
   quietly admit it through the row-preserving contract.
5. Attach partial structures under a Model Form and show compatibility separately
   from execution. Declare the interpretation of the realized result explicitly
   through Language.Structure where supported, recording any remaining gap.

The first specification should include small examples for both accepted and
refused compositions. Program composition can guide the MetaLanguage without
pretending it has solved interpretation.

## Ownership and acceptance

- **Feature:** operation definitions and compositional vocabulary.
- **Model:** Form constraints and structural compatibility.
- **Plan:** admission, ordering, lowering and execution policy.
- **Polars/BaseFrame:** executable computation and realized appearances.
- **Corpus:** identifiable witnesses and annotation provenance.
- **Language.Structure:** the explicit interpretation work we are developing.
- **Logic:** judgments and consequence under a supplied interpretation.

Empirical adequacy requires actual input/output checks. Reflexive consistency
requires preserving the grounds and identities involved in composition.
Dialectical mediation requires a refused or revised proposal to remain visible
alongside the successor determination. No source above substitutes for those
project-specific obligations.

The research result is a direction: **named, typed and inspectable Feature
composition, with structural combination and evidential judgment kept explicit.**
