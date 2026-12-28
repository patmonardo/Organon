# Exemplar 040 — Can we keep a witness without assigning a truth value?

## Principle

A document can have a place in a judgment even when its value is missing.
Keep the document, the value and the source witness together when you
save the judgment.

## Three answers to a length test

Open [Language](http://127.0.0.1:3000/doctrine/logicframe/language). The
[Feature](../../../examples.old/dataset_lf_language_gql_witnesses.rs) tests
whether a text contains more than seven Unicode scalar values.
* Café, written `café` in the Corpus, has four. Its value is false.
* The eight letters of `judgment` make its value true.
* The example explicitly withholds the test for `unassessed`. Its value is null.

Cover the decisions and look for the eighth letter. Both `judgment` and
`unassessed` have one. Why does only one receive a true value? The
example checks the document name first. For `unassessed` it records a
missing Boolean before the length comparison can decide anything.

A filter that keeps only true values hides both a failed test and a
withheld judgment. Select each document and compare its source hash.

## Follow a value home

Read the GQL pattern from left to right. A Language module holds a
Feature judgment. Each value has a witness. Returning the document
alongside the decision lets us tell which value belongs to whom.

```gql
MATCH (m:LanguageModule)-[:HAS_JUDGMENT]->(j:FeatureJudgment)
      -[:HAS_VALUE]->(v:JudgmentValue)-[:HAS_WITNESS]->(w:CorpusWitness)
RETURN v.document, v.value, w.value
```

This is the abbreviated reading of the Rust query. The example queries
the live Language, writes a LogicFrame, verifies the folder and reads
both the Language and Corpus back. It checks the query fingerprint and
all three rows before writing the [recording](../../../fixtures.old/collections/dataset/logicframe/dataset_lf_language_gql_witnesses.json).

## Reproduce

```sh
cargo run --locked -p gds --example dataset_lf_language_gql_witnesses -- --record
```

The separate [Logic example](041-logic-counterexample.md) starts with the two assessed texts.
What would go wrong if we silently counted the third as false?
