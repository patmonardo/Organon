# FlowQuery Node behavioral parity

Target: complete behavioral coverage of `ref/FlowQuery/src/graph/node.ts`,
`node_reference.ts`, `node_data.ts`, and `physical_node.ts`, adapted through
the real Node, Link and Path Components. This is a tracked target, not a claim
of completed parity or GQL conformance. Layer: Kernel. Target: conceptual
validity and empirical adequacy; grounds and source differences must remain
inspectable for reflexive consistency and dialectical mediation.

| FlowQuery behavior | Organon state |
| --- | --- |
| identifier | Component getter/setter; an empty identifier denotes an anonymous Node. |
| label | Component supports any/all label checks on scalar or list-backed record labels. Query IR still has one scalar label constraint. |
| properties / setProperty / getProperty | Component owns constraint expressions; NodeObject performs their Polars evaluation. |
| identity constraint | NodePattern expression lowered separately from property constraints. |
| entity metadata versus user properties | Current graph tables reserve `id`; FQ graph records can also store a distinct user property named `id`. That separation and the other reserved-name collisions remain pending. |
| matchesConstraints | Primitive equality without numeric/text coercion, explicit null equality, and missing-property rejection implemented. List/map host-object identity and exact JS numeric edge cases remain pending. |
| matchesLabels / matchesRecord | Component combines namespace, any/all labels, properties and identity checks; richer expression forms pending. |
| setValue / value | Component holds an optional NodeRecord binding and implements the shared AST value trait. |
| incoming / outgoing | Fixed outgoing pattern chain and data lookup available; full direction and variable-hop behavior pending. |
| setData / getData | Component owns NodeData; standalone data.rs tracks duplicate identities and independent cursor positions per hop. |
| setAccess / sourceTerms / pushedPredicates | Polars lazy sources and expression filters exist; provider capability negotiation and full expression/binding semantics pending. |
| next / find | Component scans/finds candidates and checks constraints. Rust uses a stateful cursor with explicit reset; outgoing-Link continuation is pending. Fixed-hop MATCH also uses lazy joins. |
| deferred next / find | Lazy source plans implemented; external provider protocol, pages and cancellation pending. |
| prefetchChain | Not implemented. Polars joins replace some per-record lookups, but that does not establish provider prefetch parity. |
| graph / origin | Component checks record _graph namespaces (default virtual), including find origin. Full cross-provider namespace behavior pending. |
| NodeReference | Standalone reference.rs reads a live AST binding and checks identity/origin; outgoing-Link continuation pending. Composition supplies the base Node behavior. |
| PhysicalNode | Computed lazy definitions exist; refresh, cache invalidation and provider-backed reads pending. |
| ASTNode inheritance | Shared trait supplies value/classification hooks; NodeReference composes Node. gql_ir::AstNode describes query operations. General mutable AST parent/child tree and expression protocol remain pending. |

Node's property-column access delegates to NodeObject; `with_properties`
produces a deferred Link computation. These are distinct from the Component's
property constraint expressions. DataFrame updates produce a new
Link/Path/Node; they do not mutate the original appearance. Query settings,
cursor positions and current bindings are transient: Node persistence still
stores only the DataFrame appearance.

Current primitive property equality follows FlowQuery's
`Node.matchesConstraints`, including equality of explicit null values. Do
not silently reuse that equality as Cypher's general WHERE comparison: the
language's null semantics require a separate decision and tests. Missing
columns in a constraint produce no candidates; missing projection columns
still produce a schema error in the present subset.

Next implementations should resolve pending rows with source-grounded cases
through Node -> Link -> Path -> Node. A passing small MATCH is not evidence
that all Node behavior has been ported. If source is translated directly,
preserve the upstream license and attribution.
