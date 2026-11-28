# FlowQuery Node and the BaseFrame Node Component

FlowQuery's `Node` is a **position in a graph pattern**. It carries conditions
such as a label, identity, or property constraint. During matching it finds
a candidate, binds one `NodeRecord`, and can resume the search for another.
For a pattern such as `(n:Document)`, `n` names the binding. The records it
might bind come from `NodeData` or a provider.

Start with `ref/FlowQuery/src/graph/node.ts`. Read `value()`, `next()`, and
`find()` together. They show the current record, the scan for a candidate,
and the lookup from a relationship endpoint. In FlowQuery the Node can hand
control to its outgoing Relationship. In Organon, Path drives that continuation
by advancing the Node and Link cursors. [Path parity](../path/FLOWQUERY-PARITY.md)

## What `Node` means in Organon today

The Rust [Node Component](component.rs) serves two roles. In a Path Pattern
it does the work described above. Its `AstNode` implementation exposes the
current `Option<NodeValue>`. In an ordinary BaseFrame stage, it holds a
`NodeColumn` of result values. Both roles read the same column abstraction.
Graph identity is required when those values are used as MATCH candidates.

| Name | What it carries |
| --- | --- |
| [NodeColumn](object.rs) | The ordered vector of Node values. The DataFrame backs the vector, and each row position selects one value. |
| [NodeValue](object.rs) | One value in the vector. Its properties retain the types and nulls of the DataFrame columns. `NodeRecord` is the existing MATCH name for this type. |
| [NodeObject](object.rs) | A table. Its graph constructor validates unique string IDs and builds an index. Its general constructor can hold a table without those IDs. |
| [NodeData](data.rs) | Candidate records and the index cursors used during MATCH. |
| [NodeSource](../base_frame/graph_source.rs) | A lazy computation that supplies candidate rows. The provider traits supply a separate scan and lookup boundary. |

## What the Driver can restore

The standalone [Node Driver](frames.rs) writes one open-schema Object Frame
named `properties`. The Driver reconstructs the NodeColumn
from the saved rows. A managed [Path Driver](../path/frames.rs) saves a Node occurrence
in a Pattern with its identifier, labels, identity and property expressions,
and table. Cursor positions and current bindings are working state.

The **BaseFrame Node Component** owns the NodeColumn. Its MATCH position can
bind one value from that column. The graph identity contract still needs to
account for user properties that share a name with metadata, such as `id`.

## Parity by behavior

Layer is Kernel. The targets are conceptual validity and empirical adequacy.
The comparison makes the source behavior and the Rust execution grounds
inspectable.

| FlowQuery behavior | Organon state |
| --- | --- |
| Identifier, labels, identity | The Component supports optional identifiers, any/all labels, and an identity constraint. The separate Statement query IR has a single scalar label constraint. |
| Property constraints | The Component holds expressions. Record matching evaluates primitive equality without numeric/text coercion. Explicit null equality and missing-property rejection are supported. Host-object identity and exact JavaScript numeric edge cases remain open. |
| User properties and entity identity | The graph tables reserve `id`. FlowQuery can carry both an entity ID and a user property named `id`. That separation and other reserved-name collisions remain open. |
| `next`, `find`, `value` | Node advances candidate cursors and exposes the current record. Path drives the surrounding match, including traversal in either direction and variable hops. The Statement Runner also has its separate Polars lowering. |
| `setData`, `getData` | NodeData keeps duplicate candidate IDs and independent cursor positions per hop. |
| `setAccess`, source terms, pushed predicates | The resolver can read providers through scan and lookup and materialize candidates for Path. FlowQuery's deferred traversal, prefetch, and full expression-driven source selection remain open. See [source parity](../base_frame/FLOWQUERY-SOURCE-PARITY.md). |
| Graph and origin | Node checks the row's `_graph` namespace and the origin supplied to `find`. General source selection across graphs remains open. |
| `NodeReference` | [NodeReference](reference.rs) reads a live binding and checks identity and origin. Path also correlates repeated Node identifiers. Full AST reference continuation remains open. |
| `PhysicalNode` | [PhysicalNode](physical.rs) composes Node with a virtual statement or provider. Explicit definitions can be executed and refreshed. Automatic definition selection remains open. See [virtual parity](../base_frame/FLOWQUERY-VIRTUAL-PARITY.md). |
| AST inheritance | Rust exposes the current binding through the shared AST value trait. The general mutable AST tree and expression protocol remain open. |

Node's `property` reads a column. `set_property` sets a MATCH constraint.
`with_properties` creates a deferred Link computation. FlowQuery's
`matchesConstraints` equality applies to MATCH constraints. General WHERE
expressions follow their own evaluation rules. A missing projected column
currently raises a schema error. [Expression parity](../base_frame/FLOWQUERY-EXPRESSION-PARITY.md)

Upstream MIT attribution is retained in [FLOWQUERY-LICENSE](../base_frame/FLOWQUERY-LICENSE).
