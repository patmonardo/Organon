# Exemplar 039 — Can a rejected annotation become admissible?

## Principle

Keep the sentence and the tagger fixed. A curator can change which tags a
guideline accepts. The annotation still carries the version under which
the tagger made it.

## One word, two questions

Read “a cat purrs loudly”. What does *loudly* tell you about the purring?
Now ask a narrower question. Which tag does the dictionary supply for that
word?

The [lookup example](../../../examples.old/dataset_lf_corpus_curation.rs) knows
*cat* and *purrs*. It has no entry for *loudly*. The tagger returns
`UNK`. The layer reads the part after the slash in `loudly/UNK` and checks
that value against the tagset. Nine of ten annotations pass. The refusal
survives saving and reopening the Corpus.

## Make a curator’s decision

Open [Corpus](http://127.0.0.1:3000/doctrine/logicframe/corpus). Before
switching guidelines, predict what will happen to the stored tag. The
curator adds `UNK` under `word`. That gives the tagger a licensed way to
express ignorance. We still have no adverb analysis from this dictionary.

Compare the two version stamps in the [recording](../../../fixtures.old/collections/dataset/logicframe/dataset_lf_corpus_curation.json).
The new guideline accepts all ten annotations. The older stamp remains on
the evidence. The Kernel checks the old version, the compatibility of the
change and every refusal before reporting that the layer is stale by
version alone.

## Reproduce

```sh
cargo run --locked -p gds --example dataset_lf_corpus_curation -- --record
```

The next [Language study](040-language-witness.md) asks a related
question on a fresh Corpus. If a Feature supplied no answer, can we
still say which document we asked about?
