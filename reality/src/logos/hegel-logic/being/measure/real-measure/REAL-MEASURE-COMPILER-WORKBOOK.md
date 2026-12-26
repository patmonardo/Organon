# Real Measure Compiler Workbook

Part: `COMPILER. REAL MEASURE`
Status: active
Authority: original source text only

> **Inference study** · Organon · `review_pending`
>
> **What would a record of increments omit?**
>
> Retain the identity of the state before and after a node alongside the magnitude of the increment.
>
> **Test in experience** — Follow one crossing into the next interval. Which new limit governs it?
>
> [Ground](nodal-lines.txt#L110-L135) · [Development](measureless.txt#L153-L176) · [Chapter](../REAL-MEASURE-WORKBOOK.md) · [Part A](REAL-MEASURE-PART-A-WORKBOOK.md) · [Part B](REAL-MEASURE-PART-B-WORKBOOK.md) · [Part C](REAL-MEASURE-PART-C-WORKBOOK.md)

## Authority + format lock (must persist)

- Contract reference: `WORKBOOK-CONTRACT-V1.md`
- This workbook markdown is the authoritative Knowledge Graph artifact for compiler-facing Real Measure modeling.
- Any generated Cypher/DB projection is derivative and non-authoritative.
- Future edits must preserve this exact heading order and entry schema unless a migration is explicitly recorded in `Decision:` and applied repo-wide to all affected workbooks.

## Clean-room rules

- Source authority is limited to Real Measure source files in this folder.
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

## Session: 2026-02-23 (initial scaffold)

Scope:

- files:
  - `measures.txt`
  - `nodal-lines.txt`
  - `measureless.txt`
  - `real-measure-idea.txt`
- focus: compiler-oriented relation normalization after concept-part first-order stabilization.

Decision:

- Maintain compatibility with Part A/B/C claim IDs.
- Defer compiler-specific normalization until concept-part extraction is complete.
- Avoid non-source-anchored generated content.

Review outcome:

- review_pending
- notes: initialized; ready for later compiler pass.
