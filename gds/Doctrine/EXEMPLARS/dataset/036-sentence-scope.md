# Exemplar 036 — Which verb belongs to this sentence?

## Principle

Two sentences can share a subject without sharing a verb. Following the
subject gives us candidates. To say which verb a sentence uses, we need
a link from that very sentence to that very verb.

## Try to make the birds fly

Open [Doctrine](http://127.0.0.1:3000/doctrine#studies). Choose **Birds sing.**
on the left and **fly** on the right. You can get from one to the other.

```text
s1  Birds sing.  ── SUBJECT p1 ──▶  birds  ── ACTION a2 ──▶  fly
```

That path is real. So what would go wrong if we used it to quote the sentence?
Keep **fly** selected and switch to **Birds fly.** Look for the short route.

```text
s2  Birds fly.   ───────────────── VERB r2 ────────────────▶  fly
```

Both sentences lead to the same Word node. Only the second supplies that
direct link to **fly**. The first supplies a different link, `r1`, to **sing**.
This tells us what each sentence says. Whether birds can fly is another question.

## Read the match

The [Rust example](../../../examples.old/dataset_bf_path_gql_scope.rs) builds
three patterns. Read the first two together to get the candidates.

```gql
MATCH (s:Sentence)-[p:SUBJECT]->(w)
MATCH (w)-[a:ACTION]->(v)
RETURN s.text, v.text
```

Now ask for evidence in the sentence. The inner pattern uses both the
sentence `s` from the outer match and the verb `v` from the candidate match.
Binding both names is what keeps the evidence in scope.

```gql
MATCH (s:Sentence)-[p:SUBJECT]->(w)
MATCH (w)-[a:ACTION]->(v)
WHERE EXISTS { MATCH (s)-[r:VERB]->(v) }
RETURN s.text, v.text
```

The example collects the two answers side by side. Its
[recording](../../../fixtures.old/collections/dataset/baseframe/dataset_bf_path_gql_scope.json)
pairs the projected words with the Link IDs from the Runner's witnesses.
Open **Agent evidence** for the selected pair and compare the endpoints of
the three Links. Which one changes when you hold the sentence fixed and
choose the other candidate?

The graph already supplies the subjects and verbs. The query checks those
annotations. It does not parse English.

## Replay

```sh
cargo run --locked -p gds --example dataset_bf_path_gql_scope
```

The first table supplies this study. The next two experiments look for
a particular word and then unpack the letters of each attested verb.
For another way a path can mislead us, [count the Links and Tokens in Exemplar 034](034-baseframe-gql.md).
