# FlowQuery Data stack

Layer: Kernel. Target: conceptual validity and empirical adequacy. This source
map and executable cursor/cache cases make adaptations inspectable, preserving
reflexive consistency and dialectical mediation.

| FlowQuery source | Organon implementation |
| --- | --- |
| `graph/data.ts` | `data.rs`: IndexEntry, Layer and Data |
| `graph/node_data.ts` | `node/data.rs`: NodeData composes Data and NodeObject |
| `graph/relationship_data.ts` | `link/data.rs`: LinkData composes Data and LinkObject |
| `graph/data_cache.ts` | `data_cache.rs`: query-local materialized frames and bypass policy |
| Eager loading in `graph/data_resolver.ts` | `data_resolver.rs`: resolve an explicitly bound Polars graph's Node/Link records |
| `Pattern.fetchData`, `Patterns.initialize` | Path's Pattern/Patterns use one resolver/cache per initialization |

## Data and TS inheritance

NodeData and LinkData now delegate their cursor behavior to the same Data.
Data owns a Polars frame, named indexes and a cursor Layer for each hop.
current returns a row position; the typed wrappers return NodeRecord or
LinkRecord over their Object. Records and index positions are shared when a
Data cursor is cloned, while lookup/scan positions start fresh.

IndexEntry clones share their positions and reset their cursor, as FQ does.
Arc/RwLock preserves shared additions while retaining Rust Send/Sync support.
Layer keeps index insertion order because FQ's unnamed lookup uses the first
Map entry. New hop layers clone layer zero's indexes with independent cursors.
reset rewinds all layers without rebuilding indexes.

Sequential next retains the last row after it returns false. Indexed find
moves past the end when it returns false, clearing current. This corrects the
previous duplicated cursors, which cleared current on sequential exhaustion.
Node/Link Component binding APIs still clear their value when traversal ends.

The graph subset indexes non-null strings (id/source/target). Arbitrary JS
Map keys and nullable index keys are not implemented. Data returns None before
the first row, including where TS array indexing would yield undefined.

## Cache and resolution

DataCache stores successful, unparameterized, non-provenance reads per query,
including empty frames. Arguments and provenance bypass it; errors are not
cached. A loader closure stands in for PhysicalNode/PhysicalRelationship.data
until those wrappers and VirtualStatement are ported. It receives the provenance
flag; arguments/context are captured by the caller. has_args means args is
present, including an empty map, rather than whether the map has any entries.
This implements cache policy, not provenance generation.

DataResolver currently binds one explicit GraphSources pair. Node/Link cache
keys are local to that binding. It materializes a source on first request and
returns independent typed cursors. Patterns share this resolver for one
initialization; Node-only patterns never load unused Link data. Constraints
remain in the Node/Link Components, evaluated against candidates.

DataCache, layers and indexes are runtime state. Path's Object Frames persist
source plans, appearances and pattern definitions; reading them reconstructs
fresh query data/cursors. The persisted layout is unchanged by this step.

## Still to study and port

Automatic named/qualified definition resolution, virtual-source provenance and
full AST argument evaluation remain pending. Physical Node/Link registration,
static cache/refresh and a native executable VirtualStatement slice now exist;
see `FLOWQUERY-VIRTUAL-PARITY.md`.
The first source_provider/access/context and native DefaultGraph/Database
binding slice is now implemented; see `FLOWQUERY-SOURCE-PARITY.md`. This
resolver remains an eager Polars-backed slice, not full DataResolver parity
or a replacement catalog.

Upstream MIT notice: `../node/FLOWQUERY-LICENSE`.
