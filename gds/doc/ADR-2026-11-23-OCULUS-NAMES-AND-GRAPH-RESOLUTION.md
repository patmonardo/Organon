# ADR: Oculus Names and Graph Name Resolution

- Date: 2026-11-23
- Status: Proposed research direction; no new runtime or persistence contract.
- Layer: Kernel and Logic; the Agent can inspect and orchestrate their results.
- Target: conceptual validity, with empirical adequacy for name resolution and rationale coherence for admission.
- Related: [Frame Components as Object Containers](ADR-2026-11-17-FRAME-COMPONENT-OBJECT-CONTAINERS.md), [Oculus MetaFrame handoff](../Doctrine/OCULUS/oculus-metaframe-handoff.md), and Relate's `docs/adr/0509-smallname-front-name-representation.md` in `ref/relate`.

## Context

GraphFrame's graph-query work raises a question for Oculus: how does a name
move from a language occurrence to a determination in a particular context?
GQL/Cypher names are one case; Oculus is NLP-first and cannot assume that
every linguistic occurrence behaves like a graph-query identifier.

In `ref/relate/relate/relate-names/src/lib.rs`, `SmallName` represents name
text. `Token` separately records whether a store name is unresolved, absent,
or resolved to a `TokenId`; `TokenResolver` provides a store lookup. These
tokens concern graph-store vocabulary such as labels, relationship types,
and property keys. A query variable's scope and binding are a further
question; a graph token is not a universal name, a denotation, or a proof of
meaning. Relate uses an inline encoding for some short names and shared text
for others. That is a performance choice, not a definition of Name.

## Proposed direction

Keep the following determinations distinct, even when one value carries more
than one of them:

1. **Occurrence and spelling:** the form in a source and its provenance.
2. **Language role and scope:** what the form can stand for within a language
   and where its binding is available. Query variables, labels and property
   keys need not have the same rules.
3. **Resolution:** a context-dependent result, including unresolved, absent,
   or found where that distinction is meaningful. A store-local token is not
   a globally meaningful identity and absence in one context is not absence
   everywhere.
4. **Interpretation and judgment:** what an admitted language element denotes
   under a specified interpretation, and which claims Logic can warrant.
   Name-text equality, successful lookup, and logical denotation are distinct.

These are conceptual distinctions for investigation, not a new universal
`Name` structure or a promise that all languages use the same pipeline.
Preserve original source form where needed for provenance and diagnostics;
normalization, equality, quoting and Unicode rules must be specified by the
particular language and use, not inferred from Relate's inline optimization.

## Component and Frame responsibilities

* **GraphFrame:** research and articulate graph-query names and bindings,
  including the scope and kinds that a particular query language permits.
  Its source-facing parser must not present its present ASCII subset as the
  complete GQL identifier grammar.
* **Corpus:** retain the selected source and annotations grounding an Oculus
  linguistic occurrence. **Language** holds language modules and elements;
  their names, roles and provenance require explicit interpretation.
  **Logic** judges admission and, where implemented, interpretation.
  LogicFrame holds and relates `<Corpus, Language, Logic>`.
* **Model and Feature** articulate admitted capacities and determinations;
  **Plan** mediates their execution. MetaFrame holds `<Model, Feature, Plan>`.
  **BaseFrame** holds `<GDSDataFrame, GDSLazyFrame, GDSPlan>`; its relevant
  data/schema or graph-store authorities can supply data-facing resolution.

These are research responsibilities, not a claim that a single resolution
API already connects these components. Existing candidates to inspect before
adding one include `dataset/core/schema.rs`'s `SymbolTable`,
`language/manifest.rs`'s `LanguageElement`, Language modules and ports, and
the graph and collection catalogs. Similar names do not imply one authority.

## Open decisions

* What information survives from an occurrence to a language element and a
  graph query binding, including source spans and provenance?
* Which Component owns each scope and resolution judgment, and how are
  shadowing, ambiguity and refused names reported?
* How do graph-store identity and namespace relate to DataFrame columns and
  catalog identities without equating their domains?
* What explicit interpretation, if any, connects an admitted LanguageModule
  to formal symbols and denotations? Existing Feature mediation alone does
  not establish that interpretation.
* Is compact storage or interning justified by measurements in Organon? Relate's
  `SmallName` encoding and its reported costs do not decide this for us.

## Validation criteria

* **Empirical adequacy:** demonstrate language-specific name round trips,
  binding and resolution against actual sources and data; distinguish missing
  from not-yet-resolved and verify any optimization preserves results.
* **Reflexive consistency:** report the owning Component, context, resolution
  and grounds; never imply that a name's lookup is its meaning or admission.
* **Dialectical mediation:** preserve disagreements between occurrences,
  scopes, catalogs and interpretations as inspectable cases; do not erase
  them through a premature universal name registry.

This ADR proposes a research boundary. No GQL conformance, common symbol
table, shared cross-Frame name identity, or higher-order interpretation is
claimed by it.
