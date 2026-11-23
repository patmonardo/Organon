For your GraphFrame work, I’d start with these six, in roughly this order:

1. **[ISO/IEC 39075:2024 — GQL](https://www.iso.org/standard/76120.html)**  
   The authoritative standard: property-graph data structures, operations, syntax, and semantics. ISO lists the full text for purchase and a preview; it also lists a 2026 corrigendum and a revision under development. This is the source to consult before claiming conformance.

2. **[Neo4j: GQL conformance](https://neo4j.com/docs/cypher-manual/current/appendix/gql-conformance/)**  
   Probably the most immediately useful bridge from your Cypher starting point. It separates supported mandatory and optional GQL features from unsupported features and Cypher additions. It is documentation of **Neo4j’s implementation**, not a substitute for the standard.

3. **[Graph Pattern Matching in GQL and SQL/PGQ](https://ldbcouncil.org/docs/papers/graph-pattern-matching-in-gql-and-sql-pgq.pdf)**  
   A paper by standards participants explaining the shared graph-pattern matching language. This is the place to study what `MATCH` *means*, including paths and pattern matching, rather than just how it looks. It predates publication of the standards, so check the final specification for exact requirements.

4. **[A Researcher’s Digest of GQL](https://drops.dagstuhl.de/storage/00lipics/lipics-vol255-icdt2023/LIPIcs.ICDT.2023.1/LIPIcs.ICDT.2023.1.pdf)**  
   A compact conceptual and formal introduction. Useful for seeing the language as a coherent system before diving into the full standard. It also predates the published standard.

5. **[GQL and SQL/PGQ: Theoretical Models and Expressive Power](https://www.vldb.org/pvldb/vol18/p1798-libkin.pdf)**  
   Useful for the deeper compiler question: how graph-pattern matching produces bindings and how subsequent operations work over those results. It distinguishes a formal analysis of the languages from a particular implementation.

6. **[Cypher Manual](https://neo4j.com/docs/cypher-manual/current/)**  
   The practical reference for the idiom you already know. Read it alongside the conformance page, especially when deciding whether a feature is GQL, a Cypher equivalent, or a Neo4j extension.

For your proposed direction, I’d formulate it as **a Cypher-inspired interface with GQL as the semantic target**. That leaves room to implement a chosen subset first, while being precise about which features actually conform. In particular, path semantics, repeated edges, result multiplicity, and null behavior deserve attention before calling two patterns equivalent.

One small correction to my earlier framing: the graph-pattern paper describes a shared GQL/SQL-PGQ core, but that alone should not be taken to guarantee identical outcomes in every surrounding context or implementation.
