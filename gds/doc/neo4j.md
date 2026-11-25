**I’d start by embedding Relate through its native Rust API.** The browser build is one way to run the same engine. The native engine already gives us Cypher and durable storage through a write-ahead log and checkpoints. The local checkout also shows that `relate-storage` depends on `relate-core`, so extracting storage would mean taking on internal contracts that the public Rust API already handles. [Relate repository](https://github.com/relatedb/relate) · [Native Rust API](https://docs.rs/relate/latest/relate/) · [Local storage crate](/home/pat/VSCode/Organon/ref/relate/relate/relate-storage/Cargo.toml:23)

The distinction for **Go Huge or Go Home** is **durability versus working-set size**. Relate can recover a persisted graph across processes, but it documents that the graph’s working set fits in memory. A bounded projection can limit what GDS allocates for an algorithm. It doesn’t establish that Relate itself can serve a graph larger than RAM. [Relate’s documented limits](https://github.com/relatedb/relate/blob/main/docs/limitations.md)

I’d pitch a measurable first collaboration: reopen a persisted Relate graph in a fresh process, select a subgraph in Cypher, run one Organon GDS algorithm in-process, and measure projection time, algorithm time, and peak memory separately. That gives Neo4j something concrete to evaluate before either side commits to a storage design.

**Draft to Jim Webber, whom Neo4j lists as Chief Scientist.** [Neo4j speaker profile](https://neo4j.com/graphsummit/government/)

> **Subject: A Rust graph analytics prototype for Relate**
>
> Hi Jim,
>
> I’m building Organon, a Rust graph data science system. Relate caught my attention because it brings Cypher and durable graph storage into the same process where we can run analytics.
>
> I’d like to test that combination on one practical workload. Open a persisted Relate graph, select a subgraph in Cypher, and run an Organon graph algorithm on it in-process. We’d report the cost of opening the store, projecting the graph, and running the algorithm separately, along with peak memory.
>
> The first question is how well native graph analytics fits alongside Relate today. The longer-term question is whether there’s a useful path toward larger graph workloads. If that fits the team’s direction, I’d like to discuss technical collaboration and whether Neo4j would consider supporting the prototype.
>
> Would you be open to a short conversation with someone from the Relate or GDS team?
>
> Pat

The draft is ready for review. It hasn’t been sent because I don’t have a verified delivery address or a connected email sender here.
