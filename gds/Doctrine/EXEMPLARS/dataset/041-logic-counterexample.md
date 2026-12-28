# Exemplar 041 — Which document defeats a universal claim?

## Principle

A universal claim needs every member of its domain to satisfy the
predicate. One counterexample settles it. The same interpretation can
supply a witness for an existential claim.

## Fix the domain before changing the question

The [Rust example](../../../examples.old/dataset_lf_logic_feature_fol.rs)
starts a separate Corpus containing exactly `café` and `judgment`. Each
document has a Boolean value for the Feature `long`. The example checks
every document before constructing the unary relation Long. Missing
evidence would interrupt this interpretation.

Open [Logic](http://127.0.0.1:3000/doctrine/logicframe/logic). Count the
letters in each document. Seven is the cutoff. The test is strictly
greater than seven. Only the ID of `judgment` enters the extension of Long.

## Two readings of the same relation

| Sentence | What to find | Result |
| --- | --- | --- |
| ∀x Long(x) | A document outside Long would defeat the claim | False. Four letters suffice to make café a counterexample. |
| ∃x Long(x) | A single member of Long would establish the claim | True. Judgment has eight letters. |

Select each quantifier. The domain and the extension stay in place.
The document that settles the question changes.

The evaluator checks each closed sentence. Separately, the example asks
for the assignments satisfying `Long(x)` and its negation. It checks the
two truth values against those sets before saving the [recording](../../../fixtures.old/collections/dataset/logicframe/dataset_lf_logic_feature_fol.json).
These are judgments in a finite model. They say nothing about documents
outside it.

## Reproduce

```sh
cargo run --locked -p gds --example dataset_lf_logic_feature_fol -- --record
```

Return to [the cat](037-document-judgment.md). Would the absence of an
argument for Mammal there license the same move as finding a false value here?
