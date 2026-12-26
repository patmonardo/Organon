# Quantity Compiler Workbook

Section: `COMPILER (Quantity domain scaffold)`
Status: seed_scaffold
Authority: workbook-to-compiler alignment notes

> **Inference study** · Organon · `review_pending`
>
> **Has the unit been silently changed?**
>
> Carry the unit through division and bounding so that the same magnitude can be recognized in both descriptions.
>
> **Test in experience** — Bound a strip and count its equal divisions. Locate the same endpoints in both descriptions.
>
> [Ground](magnitude.txt#L32-L58) · [Development](limiting-quantity.txt#L33-L46) · [Chapter](../PURE-QUANTITY-WORKBOOK.md) · [Part A](QUANTITY-PART-A-WORKBOOK.md) · [Part B](QUANTITY-PART-B-WORKBOOK.md) · [Part C](QUANTITY-PART-C-WORKBOOK.md)

## Purpose

- Track how Quantity workbooks project into compiler-facing structures.
- Keep conceptual-language layer separate from kernel computation semantics.
- Capture deferred compiler decisions pending IDEA pass.

## Current pass assumptions

- TypeScript layer is orchestration/agent language for workbook and graph handling.
- Kernel-level mathematics/physics execution remains in GDS, not in TS workbook logic.
- Quantity seed workbooks are conceptual and source-anchored, not computational implementations.

## Deferred decisions

- Exact projection contract from TopicMap components to singular graph components.
- Encoding rules for `Genus | Species | Ordinary` entry roles.
- Compiler normalization rules across Quantity, Quantum, and Ratio boundaries.

## Input artifacts

- `QUANTITY-PART-A-WORKBOOK.md`
- `QUANTITY-PART-B-WORKBOOK.md`
- `QUANTITY-PART-C-WORKBOOK.md`
- `QUANTITY-IDEA-WORKBOOK.md`

## Review outcome

- review_pending
- notes: scaffold only; fill after IDEA pass and contract refinement.
