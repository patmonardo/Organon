# GDSL examples (pure operations)

This folder is for **pure GDSL language operations** and avoids coupling to SDSL model/feature design definitions.

## Boundary doctrine

- **GDSL**: active ontology/program operations (Shape-Context-Morph + selected ApplicationForms).
- **SDSL**: design/specification input to compilers.
- **Dataset compiler**: may read SDSL as specification, but persisted graph/data snapshots must come from dataset projections, not model-feature definitions.

## Run the example

The [GDSL Form service](../../../src/absolute/form/README.md) uses a
single TSJSON session. The example installs a synthetic graph, previews
the Program and submits the same declaration for evaluation.

From the workspace root run

```bash
corepack pnpm exec tsx --tsconfig logic/examples/tsconfig.json logic/examples/src/gdsl/gdsl-form-program.ts
```
