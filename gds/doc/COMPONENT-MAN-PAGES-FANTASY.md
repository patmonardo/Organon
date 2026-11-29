# Oculus Component man pages

Fantasy manual for nine commands. The invocations, pipe records, and options
below are sketches. The [Frame schema map](FRAME-SCHEMA-MAP.md) describes what
the Rust adapters save today. The [external GDSL sketch](ADR-2026-11-24-GDSL-EXTERNAL-LANGUAGE-FANTASY.md)
explores a different authoring surface.

Layer: Kernel. Target: conceptual validity. Each synopsis makes the input,
the owning Component, and the result of the operation visible.

A pipe passes named objects with enough identity to follow their grounds.
For example, a document reference identifies its document in a particular
Corpus. A saved stage reference identifies its Dataset and stage. Commands
can return records for the next command or display those records for a reader.
In this sketch, inspection leaves the store alone. An explicit `--save` on
`plan run` requests a stage write. A refusal can be a recorded result of a
completed run. An unreadable input or a missing prerequisite can prevent the
command from running at all.

## node(1)

**NAME** · node — select and read appearances.

**SYNOPSIS**

```text
node select <gql-query> --from <graph>
node show --stage <stage-ref>
```

**OBJECTS** · Node identities, labels, and property rows. A saved stage's
realized appearance is also readable here.

**INPUT / OUTPUT** · A graph reference and a query produce named bindings.
A stage reference produces its realized rows.

**ERRORS** · Unknown graph or stage, invalid pattern, or unbound return name.

**EXAMPLE** · `node select 'MATCH (d:Document) RETURN d.id, d.text' --from documents`

## link(1)

**NAME** · link — follow relationships between graph objects.

**SYNOPSIS**

```text
link follow <relationship-type> --outgoing
link show --stage <stage-ref>
```

**OBJECTS** · Relationship occurrences with source, target, type, and properties.
The saved BaseFrame Link has a separate job. It holds deferred computation.

**INPUT / OUTPUT** · `follow` takes Node bindings and returns matching endpoints
with their relationship identities. `show` takes a stage reference and returns
its deferred computation description.

**ERRORS** · The traversal needs a bound Node and a graph context. An empty
match produces an empty result.

**EXAMPLE** · `node select 'MATCH (d:Document) RETURN d' --from provenance | link follow FROM_SOURCE --outgoing`
Here `FROM_SOURCE` is a proposed relationship name for the synopsis.

## path(1)

**NAME** · path — match a walk or inspect and replay a saved computation.

**SYNOPSIS**

```text
path match <pattern> --from <graph>
path explain --stage <stage-ref>
path replay --stage <stage-ref>
```

**OBJECTS** · Ordered graph patterns and their matches, or the lowered
computation retained by a BaseFrame Path.

**INPUT / OUTPUT** · A pattern produces ordered Node and Link bindings.
A stage reference allows inspection of its lowered plan or evaluation
of that plan into a new appearance.

**ERRORS** · An unresolved pattern or a source required by replay but no longer
available.

**EXAMPLE** · `path explain --stage study#0000`

## model(1)

**NAME** · model — read the Form and commitments of a Model.

**SYNOPSIS**

```text
model show <model-ref>
model form <model-ref>
model seed <model-ref>
model essence <stage-ref>
```

**OBJECTS** · Model identity, declared views, Form, Seed, and evidenced Essence.
The Seed is the commitment at the beginning. The evidenced Essence records
the commitments supported by the Features that ran.

**INPUT / OUTPUT** · A Model or stage reference returns the requested
declaration or recorded commitment.

**ERRORS** · Unknown Model or stage. An unprovided Form or Seed is reported
as absent.

**EXAMPLE** · `model essence study#0000`

## feature(1)

**NAME** · feature — describe a Feature or offer a proposal to a Model.

**SYNOPSIS**

```text
feature propose <feature-name> --for <model-ref> --expr <expression> [--mark <mark>]
feature marks --stage <stage-ref>
feature dependencies --stage <stage-ref>
```

**OBJECTS** · A named operation, its optional FeatStruct mark, and the Features
whose results it reads. A saved stage also keeps the decision and its ground.

**INPUT / OUTPUT** · `propose` emits a proposal carrying its Model reference.
`marks` and `dependencies` read the corresponding saved records.

**ERRORS** · Invalid expression or mark syntax. Appropriateness and realizability
are judged when Plan takes up the proposal.

**EXAMPLE** · `feature propose long --for document-length --expr 'len_chars(text) > 7'`

## plan(1)

**NAME** · plan — bring Feature proposals to bear on a Base.

**SYNOPSIS**

```text
plan run --base <base-ref> [--save <dataset>]
plan propose-form --model <model-ref> --form <form-ref>
plan decisions --stage <stage-ref>
```

**OBJECTS** · Authored steps, their sources, and the stage's Feature decisions.
A Form proposal reports how changing the Form would affect existing marks.

**INPUT / OUTPUT** · `run` takes Model-bound Feature proposals and a Base
reference. It returns the realized appearance, Beginning and End, and the
grounds of admission or refusal. `propose-form` returns a comparison for review.

**ERRORS** · A dependency cycle or a required output whose provider was
refused can prevent completion.

**EXAMPLE** · `feature propose long --for document-length --expr 'len_chars(text) > 7' | plan run --base study#input`

## corpus(1)

**NAME** · corpus — supply documents and their witnesses.

**SYNOPSIS**

```text
corpus select --from <corpus-ref> <gql-query>
corpus document <document-ref>
corpus layer <layer-ref>
```

**OBJECTS** · Sources, Documents, working text, annotations, and Layer Forms.
A layer names a way of annotating spans in the same documents.

**INPUT / OUTPUT** · A Corpus reference and query produce a selection of
documents with source witnesses. A layer reference returns its declared
reading and annotated spans.

**ERRORS** · Unknown document, unresolved source, or invalid layer witness.

**EXAMPLE** · `corpus layer study#pos`

## language(1)

**NAME** · language — build an interpretation over a Corpus selection.

**SYNOPSIS**

```text
language module show <module-ref>
language interpret --feature <stage-ref>:<feature-name> --predicate <name>
```

**OBJECTS** · Language modules, ports, Corpus witnesses, and Structures.
A Structure can carry realized Feature values over identified documents.

**INPUT / OUTPUT** · `interpret` takes a Corpus selection and binds the named
predicate to the realized Feature. For a Boolean Feature, true documents
enter the predicate's extension. The output includes the domain, extension,
and the identities of the supporting documents.

**ERRORS** · Missing or refused Feature, mismatched document witnesses,
or an incomplete Boolean reading. An unknown value needs an explicit
interpretation before evaluation.

**EXAMPLE** · `language interpret --feature study#0000:long --predicate Long`

## logic(1)

**NAME** · logic — evaluate a sentence under an interpretation.

**SYNOPSIS**

```text
logic evaluate <sentence>
logic proof show --stage <stage-ref> <proof-id>
logic module decisions --stage <stage-ref>
```

**OBJECTS** · Module admissions and refusals, formulas, assumptions,
and proof attempts. A truth evaluation reports what holds under a
particular interpretation. A proof attempt carries its own premises and calculus.

**INPUT / OUTPUT** · `evaluate` takes an interpretation from the pipe and
returns a truth judgment. A false universal can return counterexamples
with their Corpus references.

**ERRORS** · Malformed formula, uninterpreted symbol, or missing evidence
required by the supplied interpretation.

**EXAMPLE**

```text
corpus select --from study 'MATCH (d:Document) RETURN d' |
  language interpret --feature study#0000:long --predicate Long |
  logic evaluate 'all x.Long(x)'
```

In this sketch, stage `0000` already contains a complete Boolean `long`
Feature for the selected documents. The Rust
[Feature-to-FOL example](../examples/dataset_lf_logic_feature_fol.rs)
makes the interpretation explicitly and returns `café` as the
counterexample. That is the behavior the pipe is meant to make easy to read.
