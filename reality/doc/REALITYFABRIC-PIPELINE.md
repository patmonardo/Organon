# RealityFabric.Pipeline

Design proposal for the [Two Truth Pipeline](../../gds/doc/REALITY-ABSOLUTE-PIPELINE-DESIGN.md). The first experiment connects one Node process and its Rust GDS addon. It requires a new native adapter and a Dataset operation. Neither is implemented here.

**One determination can be examined twice without duplicating its evidence.** Oculus judges a submitted Concept against a Dataset. The Agent can inspect the grounds, change the question and return it to Oculus over the same evidence. Reality preserves the connection between those judgments. The two 3 × 3 Frames can exercise this exchange without deciding the organization of a 3³ Cube.

The Logic concern is conceptual validity and coherence of the grounds. The empirical test is whether both operations actually read the original allocation and produce checkable results.

## What crosses the boundary

| Item | Owner and lifetime | What travels |
| --- | --- | --- |
| Concept and receipt | [Oculus](../../gds/src/collections/dataset/oculus.rs) and the [Concept Bus](../../gds/src/collections/dataset/core/bus.rs), per request | Small commands, outcome, grounds and artifact references |
| Print | [Agent RealityPipe](../../model/src/sdsl/reality-pipe.ts), retained for reading | A bounded, serializable observation or proposal with lineage |
| Evidence | [Dataset artifact](../../gds/src/collections/dataset/core/dataset.rs), pinned at one version | A description of a column, never its values |
| Lease | Native adapter, one per live reader | A local object granting read access to that column |

**Zero-copy scope.** From the already materialized column through Agent inspection and Kernel reconsideration, the pipeline makes zero copies of its value buffer. TypeScript invokes operations on a native view. Indexes, scalar answers and control messages are copied. This gives no JavaScript byte access. Parsing inputs, computing columns, persistence, reloading and browser rendering have separate costs. Two loads of identical data fail the storage identity test.

## One Pulse, from Contact to a revised judgment

Take [Contact.email](../../model/examples/dashboard/app/data/schema/contact.ts) and the question of uniqueness within a proposed import. Use synthetic input. Normalize addresses with the declared record rules before grouping. A proposed Dataset plugin produces one positive count per distinct normalized email. For the example the counts are `[1, 2, 1]`. Keep the addresses out of the export.

```mermaid
sequenceDiagram
    participant A as Agent · @model
    participant R as RealityFabric.Pipeline
    participant K as Oculus · Dataset
    A->>R: Materialize email counts, revision 0
    R->>K: ConceptEnvelope C/0
    K-->>R: Admitted receipt and artifact E
    R-->>A: K0 knowing print, evidence descriptor E
    A->>R: Open E and count values greater than 1
    R-->>A: One group, read from E
    A->>R: A1 conceiving print, propose validation using E
    R->>K: ConceptEnvelope C/1 with E as input
    K-->>R: Refused receipt, one duplicate group
    R-->>A: K1 knowing print derived from A1 and K0
    A->>R: Close lease
```

1. **IN** identifies the import snapshot, Contact model and email Feature. **FOR** supplies normalization, grouping and the rule under consideration. **INFORM** is the receipt with its grounds. These are the [meanings of the handoff](../../gds/doc/ADR-2026-11-16-IN-FOR-INFORM-CONCEPT-BUS.md), independent of packet count.
2. K0 admits *production of evidence*. A1 proposes a check of the batch against the declared rule. The Agent can challenge the grouping or propose a different rule. It cannot edit E. Oculus checks the approved operation and its inputs independently of the Agent's reported number.
3. K1 refuses *batch uniqueness*. Both judgments stand. Replacing the input or changing normalization requires a new artifact and explicit lineage. A different predicate can reuse E. Even a successful batch check says nothing about concurrent database writes. PostgreSQL still enforces uniqueness at save time.

The proposed request builder must supply both rational and empirical triples in a determinate [DatasetConcept](../../gds/src/collections/dataset/core/plugin.rs). For this example they identify Contact, email and the counting or validation Plan, plus the import Corpus, its normalization language and the rule in use. A print alone cannot invoke a plugin.

### How the same evidence returns

The crucial seam is inside Rust. [DatasetOrb::dispatch](../../gds/src/collections/dataset/core/dataset.rs#L270) checks that input IDs exist, then passes the request to the plugin. It does **not** pass the Dataset. Supplying `input_artifact_ids` alone would leave the plugin without the column.

1. K0's plugin returns a counts table. Dispatch registers a clone of the table on success. Verify that the producer and registered Series still share the value buffer. Pin that Series as E. The Agent's lease refers to this pin.
2. A1 names E and an allowed rule. The native adapter resolves E under the session's Dataset lock, checks the original version and column, and builds the validation request. Put the actual artifact ID in `input_artifact_ids`. Bind the rule and a clone of the same immutable `Arc<Series>` in [DatasetPluginPayload::typed](../../gds/src/collections/dataset/core/plugin.rs#L216). Only the descriptor crosses the language boundary.
3. Submit that envelope via `OculusHandle::mediate` under the same serialization guarantee. The plugin downcasts the typed payload, checks its identity against the request and scans the pinned column. It reports the rule, duplicate group count and outcome. Only a returned receipt licenses K1. Return the outcome even on refusal.

## Identity and replay

- Reuse `ConceptCorrelationId` for one conversation. Encode `ConceptRevision(u64)` as canonical decimal text with range checks. Assign each print its own ID. A proposal and its answer share a revision. `derivedFrom` identifies the exact prints being answered.
- One writer per conversation accepts the next revision against the last receipt. A retry with the same revision and identical request returns the recorded result. Conflicting reuse, a missing parent or a stale base fails before dispatch. This first guarantee lasts for the session. It requires serialization of concurrent submissions and a request identity check, neither supplied by the bus today.
- Preserve receipt judgment, operation, artifact IDs, relevant diagnostic codes, mediation trace references and provenance. An error before a receipt, missing evidence or a cancelled read is an execution failure. None implies a refused judgment. A Kernel admission is scoped to its request. It does not set the Agent's [conclusive flag](../../task/src/policy/kernel-conclusive.ts).
- Bind each evidence ID to its Dataset, stage, artifact ID, immutable snapshot, column, type and logical length. Record a [content fingerprint](../../gds/src/collections/dataframe/fingerprint.rs) when available and require a verified snapshot for reopening after restart. Fingerprinting can scan the table. Compute it outside the handoff and charge that cost separately. Artifact names alone can be rebound.
- Keep live access outside the print. On replay, history explains the judgment even if the data is gone. A new authorized opening must resolve the exact version or return `EvidenceUnavailable`. Never substitute the latest artifact. Rehydration starts a new allocation lifetime.

### Example print sequence

These example DTOs use the current [PrintEnvelope](../../task/src/schema/prints.ts) fields. The small `metadata.pipeline` extension is proposed. The Agent adapter validates it separately, then lifts its correlation ID to the top-level RealityPipe filter field. The IDs are local examples. E is session-only. The original receipt supplies the full grounds.

```json
[
  {
    "id": "K0", "kind": "knowing", "role": "kernel",
    "timestamp": "2026-12-15T12:00:00Z", "schemaVersion": "1.0",
    "provenance": { "id": "r0", "origin": "empirical", "createdAt": "2026-12-15T12:00:00Z" },
    "metadata": { "pipeline": {
      "version": 1, "correlationId": "C", "revision": "0",
      "subject": "contact.email", "operation": "Materialize", "judgment": "Admitted",
      "evidence": { "id": "E", "dataset": "import", "stage": "group", "artifact": "counts",
        "snapshot": "batch-7", "column": "occurrences", "type": "INT", "length": 3 }
    } },
    "payload": { "summary": "Counted occurrences per normalized email." }
  },
  {
    "id": "A1", "kind": "conceiving", "role": "user", "derivedFrom": ["K0"],
    "timestamp": "2026-12-15T12:00:01Z", "schemaVersion": "1.0",
    "provenance": { "id": "p1", "origin": "reflective", "agentId": "reviewer", "createdAt": "2026-12-15T12:00:01Z" },
    "metadata": { "pipeline": {
      "version": 1, "correlationId": "C", "revision": "1",
      "subject": "contact.email", "operation": "Validate", "input": "E", "rule": "batch-unique"
    } },
    "payload": { "proposition": "Check batch uniqueness against the declared email constraint." }
  },
  {
    "id": "K1", "kind": "knowing", "role": "kernel", "derivedFrom": ["A1", "K0"],
    "timestamp": "2026-12-15T12:00:02Z", "schemaVersion": "1.0",
    "provenance": { "id": "r1", "origin": "empirical", "createdAt": "2026-12-15T12:00:02Z" },
    "metadata": { "pipeline": {
      "version": 1, "correlationId": "C", "revision": "1",
      "subject": "contact.email", "operation": "Validate", "input": "E", "rule": "batch-unique",
      "judgment": "Refused"
    } },
    "payload": { "summary": "Duplicate normalized email.", "trace": { "duplicateGroups": 1 } }
  }
]
```

## Native access contract

Keep the existing [KernelPort](../../logic/src/absolute/core/kernel-port.ts) and [TSJSON entry point](../../gds/src/applications/services/tsjson_node.rs) for control. The current `invoke(string)` has no Pipeline session. Add a session-bound control adapter and the companion reader below on the **same addon instance**. The server session owns the Dataset, enforces which evidence may be opened and serializes changes to the Dataset. No pointer, grant or lease goes through JSON, React props, event history or the browser. [Node-API wrapping](https://nodejs.org/api/n-api.html#napi_wrap) can associate the native lease with a JS object.

```ts
interface IntColumnLease {
  readonly length: number
  at(index: number): number
  countGreaterThan(limit: number): Promise<number>
  close(): void
}

interface PipelineSession {
  openIntColumn(evidenceId: string): IntColumnLease
}
```

1. Before publication, resolve the artifact from the same Dataset and receipt. Select one already materialized Polars Series. Pin an owning immutable Series reference that retains the original storage. Verify the backing range before accepting the pin. Do not keep a borrowed slice across calls. Match the exact snapshot again when binding the next Concept's input. Abort on replacement instead of silently redirecting the request.
2. Accept only a single contiguous, null-free Int32 chunk. Use `Column::as_series()`, `Series::i32()` and `cont_slice()` on the pinned owner. Respect sliced offsets. The logical type is [GDSL Int](../../gds/src/projection/codegen/values/value_type_table.rs), signed 32-bit, native byte order, four bytes per value. Check length and byte multiplication, index bounds and safe integer conversion. Empty has length zero and no readable index. Missing, null and unknown are distinct from empty. Reject overflow when producing counts.
3. Return `UnsupportedLayout` for a scalar column, other dtype, multiple chunks or nulls. No implicit cast, rechunk, collection or JSON fallback. In particular, the [generated integer array](../../gds/src/projection/codegen/values/primitive_generator.rs) uses a widening [array accessor](../../gds/src/projection/codegen/values/array_macros.rs) that allocates. It cannot supply this view.
4. Check every open against the session's authorized evidence set. Each reader gets an independent lease. A synchronous index read copies one exact integer. The asynchronous reduction retains its own strong reference until completion and runs off the JS event loop. Validate the limit as an i32. Refuse bulk extraction through repeated RPC as the standard execution plan.
5. Close in `finally`. Close is idempotent, blocks new reads and releases the reader's reference. Already started work keeps its pin through completion or cancellation. A native finalizer is a fallback. Expiry or session shutdown stops new opens and releases registry pins. Reclaim storage only after the last owner, reader and job releases it. Retaining a print never extends a pin.
6. Bound pinned bytes and active readers per session. Account for the backing allocation retained by a slice, or reject if that bound is unknown. Reserve bytes before pinning and a reader slot before opening. Charge shared storage once and return `Busy` at capacity. Limit outstanding jobs separately. Never evict an active reader to satisfy another request. If export fails after K0, retain the receipt and report the access failure separately.

An exposed writable `Int32Array` would let JavaScript change evidence still observed by Rust. The first contract deliberately exposes only native reads. A direct JS buffer, a worker, GraphDaemon and a browser each require their own ownership and copy analysis.

## What would prove it

| Check | Required observation |
| --- | --- |
| Meaning | The same synthetic input yields K0, A1 and K1 above. With all counts equal to one the validation is admitted. Rejected and revised claims remain independently readable. |
| Storage | While all owners are alive, compare the original column's effective pointer, logical length and owner identity with the lease, native reduction and revalidation input. Use a nonempty sliced column too. Keep addresses in native tests. A copied equal column must fail the check. |
| Copy budget | Instrument the export and reduction separately from grouping and hashing. Compare small and large columns. No bulk-sized temporary allocation, payload serialization or per-row JS call. Record metadata bytes and scan time separately. |
| Lifetime | Open two readers. Close one twice, replace the Dataset artifact, cancel a pending job, then close the other. Old readers retain their snapshot. A new request cannot use the replacement under the old identity. Confirm final release and budget recovery. |
| Failures | Exercise unsupported layouts, bad indices, stale revisions, unauthorized opens, duplicate delivery, exhausted budgets and missing replay evidence. No failure turns into a new judgment. |

Start with the existing print schema and pipe, then prove native storage identity with one real artifact, then add the return through `OculusHandle::mediate`. Until those checks pass, this document specifies the experiment only.
