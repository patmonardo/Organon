# Exemplar 035 — Which examples still need a lesson?

## Principle

An example becomes part of a curriculum when a reader can ask a question,
run the investigation and inspect the evidence. We can use BaseFrame to
study how far our own collection meets that standard.

## Read the catalog

Open **Doctrine** in the Dashboard. The [BaseFrame catalog](../../DATASET/baseframe.json)
contains one row per Rust example. Each row names a question and a topic.
An optional `exemplar` names the lesson that interprets the recorded result.

The [curation example](../../../examples.old/dataset_bf_framing_curation.rs)
loads the catalog through GQL. It derives `paired` from the presence of the
lesson declaration, then asks for the examples still awaiting one.
The example itself has a row. It is paired with the page you are reading.

```text
LOAD catalog AS e
WHERE e.paired = false
RETURN e.example, e.topic
```

Pick a row in the [review list](../../../fixtures.old/collections/dataset/baseframe/dataset_bf_framing_curation.json).
Its zero-based `sourceIndex` comes from the Runner's provenance. Go to that
position in the catalog and compare the example name. Path replay checks
the result table. The Dashboard tests check the declared lesson and
recording files against the repository. Whether the lesson is worth
teaching remains an editorial judgment.

## Try it

```sh
cargo run --locked -p gds --example dataset_bf_framing_curation
```

Start a reading list with the Node and Link studies. Which one would you
teach first, and what would count as evidence for its answer?
See [how to curate the collection](../../WORKBENCH.md#the-baseframe-collection).
