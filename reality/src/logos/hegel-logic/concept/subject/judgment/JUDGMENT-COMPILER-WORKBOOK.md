# Judgment Compiler Workbook

Part: `COMPILER. JUDGMENT`
Status: active
Authority: original source text only

> **Inference study** · Organon · `review_pending`
>
> **What enables the transition to syllogism?**
>
> Retain the constitution of the subject that grounds the predicate. Dropping it leaves only an asserted copula.
>
> **Test in experience** — Call a house good, then give the feature by which it meets its purpose. What work did that feature do?
>
> [Ground](necessity.txt#L430-L451) · [Development](concept.txt#L347-L374) · [Chapter](../JUDGMENT-WORKBOOK.md) · [Part A](JUDGMENT-PART-A-WORKBOOK.md) · [Part B](JUDGMENT-PART-B-WORKBOOK.md) · [Part C](JUDGMENT-PART-C-WORKBOOK.md) · [Part D](JUDGMENT-PART-D-WORKBOOK.md)

## Authority + format lock (must persist)

- Contract reference: `../../../essence/reflection/foundation/WORKBOOK-CONTRACT-V1.md`
- This workbook markdown is the authoritative Knowledge Graph artifact for compiler-facing Judgment modeling.
- Any generated Cypher/DB projection is derivative and non-authoritative.
- Future edits must preserve this exact heading order and entry schema unless a migration is explicitly recorded in `Decision:` and applied repo-wide to all affected workbooks.

## Clean-room rules

- Source authority is limited to Judgment source files in this folder.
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
  - `concept.txt`
- focus: compiler-oriented relation schema and cross-part transition contracts for Judgment

Decision:

- Maintain claim-level compatibility with `JUDGMENT-PART-A/B/C/D-WORKBOOK.md`.
- Use this file for compiler-facing relation normalization once part claims stabilize.
- Avoid adding algorithmic or generated content without source-anchored claims.

Review outcome:

- review_pending
- notes: initialized only; no entries yet.
