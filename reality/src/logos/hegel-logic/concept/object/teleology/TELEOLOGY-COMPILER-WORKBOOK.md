# Teleology Compiler Workbook

Part: `COMPILER. RELATION-TO-OPERATION TARGET MAP`
Status: active
Authority: derivative from Teleology workbooks (non-authoritative)

> **Inference study** · Organon · `review_pending`
>
> **Is the achieved object still governed by the end?**
>
> Separate the intended result, the actual product and the new purposes for which that product can serve.
>
> **Test in experience** — Compare finishing a tool with using it. In which account does the same result become a means again?
>
> [Ground](means.txt#L155-L180) · [Development](realized.txt#L574-L606) · [Chapter](../TELEOLOGY-WORKBOOK.md) · [Part A](TELEOLOGY-PART-A-WORKBOOK.md) · [Part B](TELEOLOGY-PART-B-WORKBOOK.md) · [Part C](TELEOLOGY-PART-C-WORKBOOK.md)

## Purpose

- This workbook captures compiler-target mappings from validated claim/relation structures.
- It is downstream of Part A/B/C + IDEA workbooks.

## Inputs

- `TELEOLOGY-PART-A-WORKBOOK.md`
- `TELEOLOGY-PART-B-WORKBOOK.md`
- `TELEOLOGY-PART-C-WORKBOOK.md`
- `TELEOLOGY-IDEA-WORKBOOK.md`

## Mapping contract

- Only accepted, line-anchored claims can feed operation generation.
- Relations become operation directives only after review acceptance.
- Keep speculative protocol notes in `TELEOLOGY-NOTEBOOK.ipynb` until promoted.

## Block ID convention

- Entry IDs: `obj-tel-<part>-<nnn>`
- Claim IDs: `<entry-id>-c1|c2|c3`
- Compiler proof paths must preserve these IDs unchanged.

## Working template

### OperationMap <id> — <title>

- sourceClaims: list of claim ids
- sourceRelations: list of relation ids
- protocolMode: `membership|consequentia|inherence|mixed`
- targetOperation: compiler logical operation name
- confidence: 0-1
- proofPath: ordered claim/relation chain
- status: `draft|review_pending|accepted`

## Session: 2026-02-22 (initial scaffold)

### OperationMap obj-tel-op-001 — Placeholder map

- sourceClaims:
  - `obj-tel-a-001-c1`
- sourceRelations:
  - `obj-tel-a-001:r1`
- protocolMode: mixed
- targetOperation: pending
- confidence: 0.55
- proofPath:
  - `obj-tel-a-001-c1`
  - `obj-tel-a-001:r1`
- status: review_pending

### OperationMap obj-tel-op-002 — Realization-chain placeholder

- sourceClaims:
  - `obj-tel-b-003-c2`
  - `obj-tel-c-001-c1`
- sourceRelations:
  - `obj-tel-b-003:r1`
  - `obj-tel-c-001:r1`
- protocolMode: consequentia
- targetOperation: pending
- confidence: 0.56
- proofPath:
  - `obj-tel-b-003-c2`
  - `obj-tel-b-003:r1`
  - `obj-tel-c-001-c1`
- status: review_pending

## Non-negotiable boundary

- No operation mapping may be accepted without line-anchored claim evidence in upstream part workbooks.
- No notebook-only hypothesis may be promoted directly to accepted operation maps.

## Rejection taxonomy

- reject_unanchored_claim
- reject_missing_relation_path
- reject_protocol_mode_mismatch
- reject_cross_part_reference_unresolved
