# Syllogism Compiler Workbook

Part: `COMPILER. SYLLOGISM`
Status: active
Authority: original source text only

> **Inference study** · Organon · `review_pending`
>
> **Can a transition be reconstructed from its two endpoints?**
>
> Trace the incomplete collection through the presupposed universal to the altered middle. Keep the inference open if the presupposition is missing.
>
> **Test in experience** — Name a case in which an unobserved exception is possible. Which additional premise would rule it out?
>
> [Ground](reflection.txt#L237-L275) · [Development](reflection.txt#L277-L320) · [Chapter](../SYLLOGISM-WORKBOOK.md) · [Part A](SYLLOGISM-PART-A-WORKBOOK.md) · [Part B](SYLLOGISM-PART-B-WORKBOOK.md) · [Part C](SYLLOGISM-PART-C-WORKBOOK.md)

## Authority + format lock (must persist)

- Contract reference: `../../../essence/reflection/foundation/WORKBOOK-CONTRACT-V1.md`
- This workbook markdown is the authoritative Knowledge Graph artifact for compiler-facing Syllogism modeling.
- Any generated Cypher/DB projection is derivative and non-authoritative.
- Future edits must preserve this exact heading order and entry schema unless a migration is explicitly recorded in `Decision:` and applied repo-wide to all affected workbooks.

## Clean-room rules

- Source authority is limited to Syllogism source files in this folder.
- Claims must be line-anchored.
- If uncertain, mark `review_pending` and capture an open question.
- Span boundaries must follow complete sentence groups (no mid-sentence start/end).

## TopicMap terminology contract

- Workbook = serialized artifact of one TopicMap.
- TopicMap = graph container (topics + typed relations) within the broader Knowledge Graph.
- Entry (Topic) = one topic node with id, title, key points, claims, and relations.
- Scope / section / span = textual referents for source inclusion boundaries.
- Chunk = informal analysis term only; do not use as a formal schema field.

## Working template

### Entry (Topic) `id` — `title`

- span: `lineStart-lineEnd`
- summary: one sentence
- keyPoints: (KeyPoint) 3-8 non-redundant points
- claims: (Claim) 1-3 minimum, with evidence
- relations: (Relation) typed only (`supports|contrasts|negates|sublates|presupposes|refines|transitions_to`), using labeled bullets (`r1`, `r2`, ...)

## Session: 2026-02-21 (initial scaffold)

Scope:

- files:
  - `existence.txt`
  - `reflection.txt`
  - `necessity.txt`
- focus: compiler-oriented relation schema and cross-part transition contracts for Syllogism

Decision:

- Maintain claim-level compatibility with `SYLLOGISM-PART-A/B/C-WORKBOOK.md`.
- Use this file for compiler-facing relation normalization once part claims stabilize.
- Encode SubTopic and Entry IDs as stable graph-ready topic IDs (`syl-exi-a`, `syl-exi-a-001`, etc.).
- Keep U-U-U relation handling explicit instead of flattening it into a generic formal-logic placeholder.

Review outcome:

- review_pending
- notes: the following trace is a test of reference and inferential scope. Its reconstruction awaits review.

## Induction and the ground of experience

Read [the reflection study](SYLLOGISM-PART-B-WORKBOOK.md) in the order of the argument. The claim identifiers survive the insertion of the missing step, so their numerical order differs from the order of reading.

| Claim | Operation under review | Source |
| --- | --- | --- |
| `syllo-ref-b-002-c2` | Collect the singulars under a genus and predicate a common mark. | [Experience](reflection.txt#L237-L252) |
| `syllo-ref-b-003-c1` | Ask whether the series of perceptions can supply the required completeness. | [Problem](reflection.txt#L254-L275) |
| `syllo-ref-b-003-c3` | State what would authorize excluding every counter-instance. | [Presupposition](reflection.txt#L277-L298) |
| `syllo-ref-b-003-c2` | Test whether an externally attached universal would leave any middle capable of mediating. | [Middle](reflection.txt#L299-L320) |
| `syllo-ref-c-001-c1` | Examine the particular used as representative under a universal nature. | [Analogy](reflection.txt#L324-L345) |

**Organon comparison.** In [Measure](../../../being/measure/specific-quantity/being-for-itself.txt#L79-L95) record distances and elapsed times, then distinguish the coefficient from the power. In [Appearance](../../../essence/appearance/world/law.txt#L271-L310) ask what the law itself establishes about necessity. Induction supplies a further test of the warrant. A successful fit leaves the question open.

**Withdrawal test.** Suppress `syllo-ref-b-003-c3`. One can still follow the topic links from induction to analogy. The remaining observations supply no license to exclude a counter-instance. Restoring the claim names the presupposition. Establishing that it holds in a particular application remains a separate task.

**Return from proof.** [The theorem](../../idea/cognition/idea-of-the-true.txt#L1854-L1892) raises a further question. An auxiliary construction can ground our insight into a relation. What grounds the relation in the subject matter itself?
