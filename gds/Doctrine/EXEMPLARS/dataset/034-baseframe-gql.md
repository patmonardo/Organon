# Exemplar 034 — What counts as an observation in BaseFrame?

## Principle

**Two analyses of one Token are still one occurrence of the word.**
If we count rows after following every analysis, a word with two analyses
can acquire twice the statistical weight of a word with one. The query may
execute perfectly and answer the wrong question.

The Kernel’s task here is empirical adequacy. We must be able
to say *which occurrences* entered a determination and *why those* were
the units to count. [BaseFrame](../../REFERENCES/dataset/baseframe.md)
lets us follow that question from graph identity through a Polars computation
to the evidence for a result.

## 1. How many analyses? How many Tokens?

The [Token and Lemma test](../../../src/collections/dataset/path/tests.rs#L1744)
gives us two occurrences, one Lemma and three directed Links.

| Token ID | Form | HAS_LEMMA Link ID | Lemma ID |
|---|---|---|---|
| t1 | runs | a | run |
| t1 | runs | b | run |
| t2 | ran | c | run |

Start at `t1`. Follow one analysis to the Lemma and return by a different
analysis to **the same occurrence**. In GQL notation we can read the question as

```gql
MATCH (t:Token)-[r:HAS_LEMMA]->(m:Lemma)<-[s:HAS_LEMMA]-(t)
WHERE t.id = 't1' AND t.form = 'runs'
RETURN t.id AS token, r.id AS first, m.id AS lemma, s.id AS second
```

The test constructs the pattern through Rust's typed graph DSL. The text
above is a reading aid. The repeated variable `t` requires the same Node
at both ends. The two steps must use distinct Links.

| t | r | m | s |
|---|---|---|---|
| t1 | a | run | b |
| t1 | b | run | a |

Why exclude `(a, a)`? It traverses the same Link twice. Why exclude `(a, c)`?
It reaches another occurrence, even though both occurrences have the same Lemma.
The answers are two **ordered walks** through one Token.

## 2. How can we tell that two executions agree?

1. Walk the live Pattern. Each call to `Path::next_match()` that succeeds
   supplies a binding for `t`, `r`, `m` and `s`. Record all four identities.
2. Issue the same request as a Statement. BaseFrame lowers the fixed hops
   into lazy Polars joins and predicates. The Runner collects the result
   with provenance enabled.
3. Compare each row's four projected values with its recorded bindings.
   Sort the tuples from each execution and compare them, keeping repetitions.
4. Replay the result BaseFrame's Path. Compare the resulting Node fingerprint
   with the original result Node fingerprint.

The third check would catch a substitution of `c` for `b` even if the row
count stayed at two. The fourth asks a different question. Can the retained
plan reproduce the table? The Runner holds the original binding evidence.

## 3. What does a bit of surprisal measure?

The [unigram example](../../../examples.old/dataset_bf_path_gql_surprisal.rs)
starts a **second, independent** experiment. Its eight Nodes are observed
Tokens. Each contributes once, including every repetition of the same word.

```text
ID     t1     t2    t3     t4   t5     t6    t7     t8
word   birds  sing  birds  fly  birds  sing  birds  rest
```

Here NLP is already doing statistical learning. We fit an unsmoothed
unigram model by relative frequency. For an observed word $w$, its fitted
probability and surprisal in bits are

$$
\hat p(w) = \frac{n(w)}{8}, \qquad I(w) = -\log_2 \hat p(w).
$$

In GQL notation, group by the word before computing the probability.

```gql
MATCH (t:Token)
WITH t.word AS word, count(t.word) AS n
WITH word, n, n / 8.0 AS p
RETURN word, n, p, round(-log(p) / log(2), 3) AS bits
```

| Word | Count | Probability | Bits | Tokens contributing to the count |
|---|---:|---:|---:|---|
| birds | 4 | 1/2 | 1 | t1, t3, t5, t7 |
| sing | 2 | 1/4 | 2 | t2, t6 |
| fly | 1 | 1/8 | 3 | t4 |
| rest | 1 | 1/8 | 3 | t8 |

Read the row for *sing* backwards. We obtain two bits from a probability of
one quarter. The numerator comes from the two bindings for `t2` and `t6`.
The denominator comes from the entire input table. The example supplies
that total as a literal **before** matching. If the table also contained
Lemma Nodes, we would have to restrict the denominator to Token occurrences.

The example expresses the estimator directly in GQL aggregates and Polars
expressions. Compare it with [MLE and LanguageModel::logscore](../../../src/ml/nlp/stats/lm.rs).
With the same vocabulary and counts, unigram surprisal is the negative
of the model's base-two log score. This exercise measures observed frequencies.
Predictive adequacy on unseen text would require a separate evaluation.

## Read and run

Open **BaseFrame** in the Organon Dashboard. Select a path to follow its
Links, then select **Unigram surprisal** and trace a word to its Tokens.
Compare the two Polars plans and expand **Path replay**. The Dashboard
reads the two GQL blocks above as notation and displays the
[recorded Rust results](../../../fixtures.old/collections/dataset/baseframe/dataset_bf_path_gql_surprisal.json).

From the Organon root, run the witness comparison and then the estimator.

```sh
cargo test --locked -p gds --lib token_lemma_walk_agrees_with_statement_witnesses_and_replay
cargo run --locked -p gds --example dataset_bf_path_gql_surprisal
```

Append `-- --record` to the second command to replace the Dashboard
recording. The [recorder](../../../examples.old/support/baseframe_recording.rs)
executes both Statements, captures their plans and checks each Path replay.
The live traversal comparison belongs to the separate Rust test.

**Exercise.** Return to the first table. Sample uniformly from its three
analysis Links. What probability do you assign to *runs*? Now sample
uniformly from its two Tokens. The change from $2/3$ to $1/2$ comes entirely
from the choice of observation. Both estimates have a defensible meaning
once we name the population.

## In Studio, what does the 2 mean?

Open [Directory · Method counts](http://localhost:3000/catalog?view=gql&query=counts)
and choose **Collect**. Select the **2** beside DataFrame. Switch between
**Path 1** and **Path 2**. One pairs the two declarations of `compile`.
The other pairs the two declarations of `collect`.

**One observation is a pair of methods with the same name.** The last
three clauses tell us how those observations become a number.

```gql
WITH q.name AS plugin, count(b.id) AS methods
RETURN plugin, methods
ORDER BY methods DESC, plugin ASC
```

The group key `q.name` stays DataFrame on both paths. The input `b.id`
changes. Each non-null input adds one. If two paths reached the same
Method, both would count. That is the same distinction we saw between
analysis Links and Tokens.

**Experiment.** Add `AND b.name = "collect"` to the WHERE line. Predict
which column will change and which path will remain. Collect again, then
choose **Reset** to compare with the original Plugin declarations.

**Next reading.** [The Path example](../../../examples.old/dataset_bf_path_gql.rs)
queries the definition of a Pattern before executing it. Compare the
definition, the matches and the restored Path with the
[BaseFrame reference](../../REFERENCES/dataset/baseframe.md).
