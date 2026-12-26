# Cognition Compiler Workbook

Part: `COMPILER. RELATION-TO-OPERATION TARGET MAP`
Status: active
Authority: derivative from Cognition workbooks (non-authoritative)

> **Inference study** · Organon · `review_pending`
>
> **Does fulfilling the aim settle the account of the object?**
>
> Compare the world presupposed before action with what the action reveals about its conditions.
>
> **Test in experience** — Compare the intended change, what was done and what actually resulted. Where does the result correct the intention?
>
> [Ground](idea-of-the-true.txt#L2165-L2197) · [Development](idea-of-the-good.txt#L331-L364) · [Chapter](../COGNITION-WORKBOOK.md) · [Part A](COGNITION-PART-A-WORKBOOK.md) · [Part B](COGNITION-PART-B-WORKBOOK.md)

## Purpose

- This workbook captures compiler-target mappings from validated claim/relation structures.
- It is downstream of Part A/B + IDEA workbooks.

## Inputs

- `COGNITION-PART-A-WORKBOOK.md`
- `COGNITION-PART-B-WORKBOOK.md`
- `COGNITION-IDEA-WORKBOOK.md`

## Mapping contract

- Only accepted, line-anchored claims can feed operation generation.
- Relations become operation directives only after review acceptance.
- Keep speculative protocol notes in notebooks until promoted.

## Working template

### OperationMap <id> — <title>

- sourceClaims: list of claim ids
- sourceRelations: list of relation ids
- protocolMode: `membership|consequentia|inherence|mixed`
- targetOperation: compiler logical operation name
- confidence: 0-1
- proofPath: ordered claim/relation chain
- status: `draft|review_pending|accepted`

## Session: 2026-02-23 (initial scaffold)

### OperationMap cog-op-001 — True analytic-to-synthetic transition map

- sourceClaims:
  - `cogni-tru-a-001-c2`
  - `cogni-tru-a-002-c2`
  - `cogni-tru-a-003-c1`
- sourceRelations:
  - `cogni-tru-a-001-r1`
  - `cogni-tru-a-002-r2`
- protocolMode: mixed
- targetOperation: cognition_transition_projection
- confidence: 0.69
- proofPath:
  - `cogni-tru-a-001-c2`
  - `cogni-tru-a-001-r1`
  - `cogni-tru-a-002-c2`
  - `cogni-tru-a-002-r2`
  - `cogni-tru-a-003-c1`
- status: review_pending

### OperationMap cog-op-002 — Good-to-absolute consummation map

- sourceClaims:
  - `cogni-god-002-c2`
  - `cogni-god-003-c2`
  - `con-idea-cog-004-c1`
- sourceRelations:
  - `cogni-god-002-r2`
  - `con-idea-cog-003-r2`
- protocolMode: mixed
- targetOperation: practical_consummation_projection
- confidence: 0.72
- proofPath:
  - `cogni-god-002-c2`
  - `cogni-god-002-r2`
  - `cogni-god-003-c2`
  - `con-idea-cog-003-r2`
  - `con-idea-cog-004-c1`
- status: review_pending

Notes:

- No Part C operation input is defined for Cognition by design in this pass.
- Operation targets remain placeholders until review outcomes are accepted.
