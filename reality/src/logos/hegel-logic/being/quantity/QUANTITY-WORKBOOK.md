# Quantity Workbook

Status: active
Authority: source-guided, distillation-assisted

> **Inference study** · Organon · `review_pending`
>
> **What gives an amount its own determination?**
>
> Units permit a limit to be fixed and exceeded. A ratio makes the relation of varying amounts itself determinate.
>
> **Test in experience** — Change units in two measurements. Which conversions preserve their ratio?
>
> [Ground](quantity/pure-quantity.txt#L4-L18) · [Development](ratio/powers.txt#L120-L140) · [Pure Quantity](PURE-QUANTITY-WORKBOOK.md) · [Quantum](QUANTUM-WORKBOOK.md) · [Ratio](RATIO-WORKBOOK.md)

## Reading note

- This is a synthetic container workbook for the whole `quantity/` folder.
- Read it to follow the folder-level architectonic from pure quantity, through quantum, into ratio.
- Its task is to preserve the high-level spine of the Quantity section within the Sphere of Being.
- Use the readable subchapter files [PURE-QUANTITY-WORKBOOK.md](PURE-QUANTITY-WORKBOOK.md), [QUANTUM-WORKBOOK.md](QUANTUM-WORKBOOK.md), and [RATIO-WORKBOOK.md](RATIO-WORKBOOK.md) for the detailed readable walk-through.

## Quick orientation

- First question: what is being fixed here?
  Answer: the folder-level sequence in which qualitative determinateness becomes indifferent, takes explicit limit as quantum, and returns into qualitative determination as ratio.
- Second question: what is the central operator of the folder as a whole?
  Answer: externality becoming immanent to determination.
- Third question: where does the folder lead?
  Answer: into measure.

## Authority + format lock (must persist)

- Working extraction references: `quantity-idea.txt`, `quantity/quantity-idea.txt`, `quantum/quantum-idea.txt`, `ratio/ratio-idea.txt`, and `QUANTITY-DISTILLATION.md`
- Upstream source authority: `quantity-idea.txt`, `quantity/quantity-idea.txt`, `quantum/quantum-idea.txt`, `ratio/ratio-idea.txt`
- This workbook covers the whole `quantity/` folder as a container surface.

## Clean-room rules

- Keep the pass on the Hegel Being side.
- Do not collapse the folder-level container into one of its child chapter-clusters.
- Do not duplicate the chapter-level workbooks entry by entry.
- Every accepted claim must have line-anchored evidence.
- If uncertain, mark `review_pending`.

## Session: 2026-04-06 (quantity-folder container pass)

Scope:

- files:
  - `quantity-idea.txt`
  - `quantity/quantity-idea.txt`
  - `quantum/quantum-idea.txt`
  - `ratio/ratio-idea.txt`
  - `QUANTITY-DISTILLATION.md`
- pass policy: 1 marker entry + 3 analytic entries

Decision:

- Preserve the folder-driven pattern by treating this file as the readable architectonic surface for the whole `quantity/` folder.
- Use `PURE-QUANTITY` for the first readable subchapter so the section container `QUANTITY-*` stays distinct from the local `quantity/` child folder.
- Keep the emphasis on the folder sequence: `quantity/`, `quantum/`, `ratio/`.
- Preserve the older local compiler, idea, part, and notebook stacks as denser legacy support rather than replacing them.

### Entry hegel-being-quantity-folder — Marker `Quantity`

- sourceFiles:
  - `quantity-idea.txt`
  - `quantity/quantity-idea.txt`
  - `quantum/quantum-idea.txt`
  - `ratio/ratio-idea.txt`
- lineSpans:
  - `quantity-idea.txt:1-64`
  - `quantity/quantity-idea.txt:1-4`
  - `quantum/quantum-idea.txt:1-23`
  - `ratio/ratio-idea.txt:1-81`
- summary: The `quantity/` folder unfolds as one high-level movement from pure quantity, through quantum and infinity, into ratio as the threshold of measure.

Key points: (KeyPoint)

- k1. Quantity is determinateness indifferent to being.
- k2. The first field is pure quantity.
- k3. The middle field is quantum.
- k4. The final field is ratio.
- k5. Quantity culminates in the transition to measure.

Claims: (Claim)

- c1. id: hegel-being-quantity-folder-c1
  - subject: quantity_folder
  - predicate: unfolds_through
  - object: pure_quantity_quantum_and_ratio
  - modality: asserted
  - confidence: 0.98
  - evidence:
    - `quantity-idea.txt:1-64`

- c2. id: hegel-being-quantity-folder-c2
  - subject: quantity_folder
  - predicate: culminates_in
  - object: measure_threshold
  - modality: asserted
  - confidence: 0.98
  - evidence:
    - `quantity-idea.txt:55-64`
    - `ratio/ratio-idea.txt:67-81`

Relations: (Relation)

- r1. type: unfolds_to
  - targetEntryId: hegel-being-quantity-pure-folder
  - targetWorkbook: `QUANTITY-WORKBOOK.md`
  - note: quantity begins with pure continuity and discreteness.
  - sourceClaimIds: [`hegel-being-quantity-folder-c1`]
  - sourceKeyPointIds: [`k2`]
  - targetClaimIds: [`hegel-being-quantity-pure-folder-c1`, `hegel-being-quantity-pure-folder-c2`]

- r2. type: unfolds_to
  - targetEntryId: hegel-being-quantity-quantum-folder
  - targetWorkbook: `QUANTITY-WORKBOOK.md`
  - note: quantity then becomes determinate quantum and infinity.
  - sourceClaimIds: [`hegel-being-quantity-folder-c1`]
  - sourceKeyPointIds: [`k3`]
  - targetClaimIds: [`hegel-being-quantity-quantum-folder-c1`, `hegel-being-quantity-quantum-folder-c2`]

- r3. type: unfolds_to
  - targetEntryId: hegel-being-quantity-ratio-folder
  - targetWorkbook: `QUANTITY-WORKBOOK.md`
  - note: quantity completes itself as ratio and passes into measure.
  - sourceClaimIds: [`hegel-being-quantity-folder-c1`, `hegel-being-quantity-folder-c2`]
  - sourceKeyPointIds: [`k4`, `k5`]
  - targetClaimIds: [`hegel-being-quantity-ratio-folder-c1`, `hegel-being-quantity-ratio-folder-c2`]

Review outcome:

- review_pending
- notes: this marker fixes the top-level `quantity/` surface as a true container artifact.

### Entry hegel-being-quantity-pure-folder — `Quantity`: the `quantity/` opening field

- sourceFiles:
  - `quantity/quantity-idea.txt`
  - `quantity/pure-quantity.txt`
  - `quantity/magnitude.txt`
  - `quantity/limiting-quantity.txt`
- lineSpans:
  - `quantity/quantity-idea.txt:1-4`
  - `quantity/pure-quantity.txt:1-67`
  - `quantity/magnitude.txt:1-59`
  - `quantity/limiting-quantity.txt:1-47`
- summary: The `quantity/` subchapter gives pure quantity as the unity of continuity and discreteness, and turns this unity into quantum through limiting quantity.

Key points: (KeyPoint)

- k1. Pure quantity is the unity of continuity and discreteness.
- k2. Continuous and discrete magnitude are each the whole quantity.
- k3. Limiting quantity turns pure quantity into quantum.

Claims: (Claim)

- c1. id: hegel-being-quantity-pure-folder-c1
  - subject: pure_quantity_subchapter
  - predicate: captures
  - object: continuity_and_discreteness_as_unity
  - modality: asserted
  - confidence: 0.98
  - evidence:
    - `quantity/pure-quantity.txt:1-67`
    - `quantity/magnitude.txt:1-59`

- c2. id: hegel-being-quantity-pure-folder-c2
  - subject: pure_quantity_subchapter
  - predicate: turns_toward
  - object: quantum
  - modality: asserted
  - confidence: 0.98
  - evidence:
    - `quantity/limiting-quantity.txt:1-47`

Relations: (Relation)

- r1. type: transitions_to
  - targetEntryId: hegel-being-quantity-quantum-folder
  - targetWorkbook: `QUANTITY-WORKBOOK.md`
  - note: limiting quantity produces quantum.
  - sourceClaimIds: [`hegel-being-quantity-pure-folder-c2`]
  - sourceKeyPointIds: [`k3`]
  - targetClaimIds: [`hegel-being-quantity-quantum-folder-c1`]

- r2. type: unfolds_to
  - targetEntryId: hegel-quantity-pure
  - targetWorkbook: `PURE-QUANTITY-WORKBOOK.md`
  - note: the detailed readable surface for this subchapter is the Pure Quantity workbook.
  - sourceClaimIds: [`hegel-being-quantity-pure-folder-c1`, `hegel-being-quantity-pure-folder-c2`]
  - sourceKeyPointIds: [`k1`, `k2`, `k3`]
  - targetClaimIds: [`hegel-quantity-pure-c1`, `hegel-quantity-pure-c2`, `hegel-quantity-pure-c3`]

Review outcome:

- review_pending
- notes: this entry keeps the first quantity field at chapter scale.

### Entry hegel-being-quantity-quantum-folder — `Quantity`: the `quantum/` field of determinate quantity

- sourceFiles:
  - `quantum/quantum-idea.txt`
  - `quantum/quantum.txt`
  - `quantum/number.txt`
  - `quantum/infinity.txt`
- lineSpans:
  - `quantum/quantum-idea.txt:1-23`
  - `quantum/quantum.txt:1-304`
  - `quantum/number.txt:1-136`
  - `quantum/infinity.txt:1-339`
- summary: The `quantum/` subchapter gives quantity as explicit limit, unfolds number and degree, and culminates in quantitative infinity as the threshold of ratio.

Key points: (KeyPoint)

- k1. Quantum is quantity with explicit limit.
- k2. Number gives its first complete determinateness.
- k3. Extensive and intensive quantum reveal quantum's contradiction.
- k4. Quantitative infinity turns quantum toward ratio.

Claims: (Claim)

- c1. id: hegel-being-quantity-quantum-folder-c1
  - subject: quantum_subchapter
  - predicate: captures
  - object: explicit_limit_as_number_and_degree
  - modality: asserted
  - confidence: 0.97
  - evidence:
    - `quantum/quantum-idea.txt:1-23`
    - `quantum/number.txt:1-136`
    - `quantum/quantum.txt:1-304`

- c2. id: hegel-being-quantity-quantum-folder-c2
  - subject: quantum_subchapter
  - predicate: turns_toward
  - object: ratio
  - modality: asserted
  - confidence: 0.97
  - evidence:
    - `quantum/infinity.txt:200-339`

Relations: (Relation)

- r1. type: transitions_to
  - targetEntryId: hegel-being-quantity-ratio-folder
  - targetWorkbook: `QUANTITY-WORKBOOK.md`
  - note: the restored qualitative determination of quantum is ratio.
  - sourceClaimIds: [`hegel-being-quantity-quantum-folder-c2`]
  - sourceKeyPointIds: [`k4`]
  - targetClaimIds: [`hegel-being-quantity-ratio-folder-c1`]

- r2. type: unfolds_to
  - targetEntryId: hegel-quantity-quantum
  - targetWorkbook: `QUANTUM-WORKBOOK.md`
  - note: the detailed readable surface for this subchapter is the Quantum workbook.
  - sourceClaimIds: [`hegel-being-quantity-quantum-folder-c1`, `hegel-being-quantity-quantum-folder-c2`]
  - sourceKeyPointIds: [`k1`, `k2`, `k3`, `k4`]
  - targetClaimIds: [`hegel-quantity-quantum-c1`, `hegel-quantity-quantum-c2`, `hegel-quantity-quantum-c3`]

Review outcome:

- review_pending
- notes: this entry keeps Quantum at chapter scale over its larger internal stack.

### Entry hegel-being-quantity-ratio-folder — `Quantity`: the `ratio/` field of returned quantity

- sourceFiles:
  - `ratio/ratio-idea.txt`
  - `ratio/ratio.txt`
  - `ratio/inverse.txt`
  - `ratio/powers.txt`
- lineSpans:
  - `ratio/ratio-idea.txt:1-81`
  - `ratio/ratio.txt:1-110`
  - `ratio/inverse.txt:1-268`
  - `ratio/powers.txt:1-140`
- summary: The `ratio/` subchapter gives quantity its determinateness in another quantum, develops direct and inverse ratio, and culminates in powers and the transition to measure.

Key points: (KeyPoint)

- k1. Ratio gives quantity its determinateness in another quantum.
- k2. The exponent becomes the qualitative center of the relation.
- k3. The ratio of powers returns quantity into itself.
- k4. Ratio passes into measure.

Claims: (Claim)

- c1. id: hegel-being-quantity-ratio-folder-c1
  - subject: ratio_subchapter
  - predicate: captures
  - object: quantity_returned_into_qualitative_relation
  - modality: asserted
  - confidence: 0.98
  - evidence:
    - `ratio/ratio-idea.txt:1-66`
    - `ratio/ratio.txt:1-110`
    - `ratio/inverse.txt:1-268`

- c2. id: hegel-being-quantity-ratio-folder-c2
  - subject: ratio_subchapter
  - predicate: culminates_in
  - object: measure
  - modality: asserted
  - confidence: 0.98
  - evidence:
    - `ratio/ratio-idea.txt:67-81`
    - `ratio/powers.txt:107-140`

Relations: (Relation)

- r1. type: unfolds_to
  - targetEntryId: hegel-quantity-ratio
  - targetWorkbook: `RATIO-WORKBOOK.md`
  - note: the detailed readable surface for this subchapter is the Ratio workbook.
  - sourceClaimIds: [`hegel-being-quantity-ratio-folder-c1`, `hegel-being-quantity-ratio-folder-c2`]
  - sourceKeyPointIds: [`k1`, `k2`, `k3`, `k4`]
  - targetClaimIds: [`hegel-quantity-ratio-c1`, `hegel-quantity-ratio-c2`, `hegel-quantity-ratio-c3`]

Review outcome:

- review_pending
- notes: this entry fixes the quantity-to-measure handoff at the chapter-cluster scale.
