# Chemism Part A Workbook

Part: `A. CHEMICAL OBJECT`
Status: active
Authority: original source text only

> **Inference study** · Organon · `review_pending`
>
> **Why does the object initiate a process?**
>
> The reference to another belongs to its nature. The opposition of two separate objects divides what their concept holds together.
>
> **Test in experience** — Use Hegel’s comparison with friendship. Which determinations require another participant?
>
> [Ground](object.txt#L4-L29) · [Development](object.txt#L58-L83) · [Chapter](../CHEMISM-WORKBOOK.md)

## Authority + format lock (must persist)

- Contract reference: `../../../essence/reflection/foundation/WORKBOOK-CONTRACT-V1.md`
- This workbook markdown is the authoritative Knowledge Graph artifact for this part.
- Any generated Cypher/DB projection is derivative and non-authoritative.
- Future edits must preserve this exact heading order and entry schema unless a migration is explicitly recorded in `Decision:` and applied repo-wide to all affected workbooks.

## Clean-room rules

- Use only `object.txt` as authority.
- Every accepted claim must have line-anchored evidence.
- If uncertain, mark `review_pending` and capture an open question.
- Span boundaries must follow complete sentence groups (no mid-sentence start/end).

## TopicMap terminology contract

- Workbook = serialized artifact of one TopicMap.
- TopicMap = graph container (topics + typed relations) within the broader Knowledge Graph.
- Entry (Topic) = one topic node with id, title, key points, claims, and relations.
- Scope / section / span = textual referents for source inclusion boundaries.
- Chunk = informal analysis term only; do not use as a formal schema field.

## Working template

### Entry (Topic) <id> — <title>

- span: `<lineStart-lineEnd>`
- summary: one sentence
- keyPoints: (KeyPoint) 3-8 non-redundant points
- claims: (Claim) 1-3 minimum, with evidence
- relations: (Relation) typed only (`supports|contrasts|negates|sublates|presupposes|refines|transitions_to`), using labeled bullets (`r1`, `r2`, ...)

## Session: 2026-02-22 (study-first scaffold)

Scope:

- file: `object.txt`
- fixed range: `4-83`
- segmentation basis: block-first (to be refined into moments during review)

Decision:

- Replace the initial deferral with one provisional entry for the three paragraphs of `object.txt`. Treat the examples as extensions of scope.

### Entry chemi-obj-001 — Why the chemical object initiates a process

Span:

- sourceFile: `object.txt`
- lineStart: 4
- lineEnd: 83

Summary:

Can the object be understood in isolation? Its particular determinateness belongs to the other object as well. The relation constitutive of both is divided between them in existence. This is the tension from which the process begins.

Key points: (KeyPoint)

- k1. Reference to the other enters the nature of the object.
- k2. The two determinations belong to one concept while the opposed moments exist in two objects.
- k3. The object's one-sided existence conflicts with its own concept.
- k4. Hegel extends the schema beyond the field from which he takes its name.

Claims: (Claim)

- c1. id: chemi-obj-001-c1
  - subject: chemical_object
  - predicate: contains_in_its_nature
  - object: determinate_reference_to_another
  - modality: asserted
  - evidence:
    - [4-18] the contrast with mechanism concerns the place of reference to another in the determination of each.

- c2. id: chemi-obj-001-c2
  - subject: difference_between_whole_concept_and_one_sided_existence
  - predicate: moves_the_object_to_initiate
  - object: process
  - modality: asserted
  - evidence:
    - [19-29] the inner totality and the determinateness of the singular diverge.
    - [44-65] the opposed moments exist as two objects. Understanding one requires the other.
    - [66-83] reflection into the whole makes this an internal tension and the object initiates the process.

- c3. id: chemi-obj-001-c3
  - subject: schema_of_non_indifference
  - predicate: is_extended_to
  - object: meteorological_living_and_spiritual_relations
  - modality: asserted
  - evidence:
    - [31-42] the range of examples extends to friendship. This passage establishes a comparison.

Claim ↔ key point map:

- c1 -> k1
- c2 -> k2, k3
- c3 -> k4

Relations: (Relation)

- r1. type: presupposes
  - targetEntryId: chemi-obj-001
  - note: An external comparison alone would leave the object indifferent to the relation.
  - sourceClaimIds: [`chemi-obj-001-c2`]
  - sourceKeyPointIds: [`k2`, `k3`]
  - targetClaimIds: [`chemi-obj-001-c1`]
  - logicalOperator: presuppositional_link
  - analysisMode: second_order_inference

- r2. type: transitions_to
  - targetEntryId: chemi-pro-001
  - note: The tension specified here becomes reciprocal striving in the opening of the process.
  - sourceClaimIds: [`chemi-obj-001-c2`]
  - sourceKeyPointIds: [`k3`]
  - targetClaimIds: [`chemi-pro-001-c1`]
  - logicalOperator: sequential_transition
  - analysisMode: first_order_claim_projection

Review outcome:

- review_pending
- notes: Test whether a proposed comparison preserves non-indifference before carrying it into the process.
