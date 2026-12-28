# Exemplar 037 — Why is the cat undetermined?

## Principle

A rule can tell us more than its premise without telling us everything in
the Model. If we know that every dog is a mammal, learning that a document
does not say “dog” leaves the mammal question open.

## Begin with the middle row

Open [the document study](http://127.0.0.1:3000/doctrine/documents).
Read the middle row from left to right. Its text is `cat`. The test
`is_dog` returns **false**. The conclusion `is_mammal` remains **undetermined**.

Now change the premise to **Cat**. Keep your eye on the same row.
Which changed, the text of the document or the grounds for the conclusion?

The Corpus consists of three one-word documents. We use the words as
labels. A judgment here concerns a document in this small interpretation.
No biological observation has taken place.

## BaseFrame · What is present?

Compare [01-dog.txt](../../../fixtures.old/collections/dataset/dataset_oculus/sources/01-dog.txt)
with [03-dog.txt](../../../fixtures.old/collections/dataset/dataset_oculus/sources/03-dog.txt).
They occupy two places in the Corpus and share one source hash. The file ID
keeps the judgments distinct. With [02-cat.txt](../../../fixtures.old/collections/dataset/dataset_oculus/sources/02-cat.txt)
there are three documents and two distinct sources.

The realized BaseFrame carries rows keyed by file ID. The Link holds the
deferred computation and the Path its executable plan. Look at the Plan's
filter. It asks whether the Feature has a value. Both true and false pass.
If we kept only true rows, the counterexample to “every document says dog”
would vanish before Logic could see it.

## MetaFrame · Which questions fit this Model?

The Model places dog and cat under mammal. It licenses the attribute
`text` for that family. A Feature compares the text with one of the two
labels. Its mark declares the sort that the Feature intends.

The [example](../../../examples.old/dataset_dsl_oculus.rs) also proposes
`is_bird`. Both runs refuse it. Try to locate the refusal in the table of
Boolean values. You cannot. The schema rejected the proposal before it
could supply a column. Adding a document would leave that schema unchanged.

## LogicFrame · What follows?

Read the rule for one document d.

```text
The admitted Feature is true of d.
The text of d witnesses its specific sort.
The schema places that sort under mammal.
──────────────────────────────────────────
The subsort rule licenses is_mammal(d).
```

The [rule in Logic](../../../src/collections/dataset/logic/system.rs)
checks the taxonomy and the document witnesses. Without a positive
premise and matching witness it leaves the conclusion open. The cat
belongs to the taxonomy in both runs. The **Dog** run never applies
the **Cat** premise. The runs are independent.

Now read the quantified formulas. In the Dog run, one document suffices
to establish `exists x.Dog(x)`. One counterexample suffices to defeat
`all x.Dog(x)`. Select that counterexample. We have enough evidence to
settle the universal question and still lack a conclusion about that
document from the dog rule. Both judgments are sound.

## Reproduce the comparison

The [recording](../../../fixtures.old/collections/dataset/dataset_oculus/document-subsort.json)
comes from two direct fits on the same Corpus. The Shell workflow uses
the Dog premise, saves a Learning stage and resumes it for review.

```sh
cargo run --locked -p gds --example dataset_dsl_oculus -- --record
bash gds/Doctrine/workbench.sh run documents
```

[Open the component in Shell](http://127.0.0.1:3000/doctrine/shell?component=analytics.execute)
to see how the host binds the workflow. Return to
[Exemplar 036](036-sentence-scope.md) and ask what a missing VERB link can
tell us about the birds.
