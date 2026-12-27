# FormDB Architecture - Tags, Facets, Signatures

## GivenForm in Logic and BaseFrame

[FormDB](../src/repository/formdb.ts) holds the records of all six Form Engines.
A [GivenForm declaration](../src/schema/formdb.ts) names one record at each
position. [Root Shapes](../src/schema/root-shapes.ts) supplies the transitions
within each triad and the reasons for the correspondences across them.

| Principle | Corresponds to | Law (Principled Effect) |
| --- | --- | --- |
| Shape (`FormShape`) | Identity | Entity |
| Context | Scope of validity | Property |
| Morph | Ground of the relation | Aspect |

The [Supplier contact example](../examples/formdb.json) declares the six
Pillars in Logic. [Studio](../../model/examples/studio/supplier-form.ts)
selects the [Supplier SDSL](../../model/examples/studio/suppliers.sdsl.json)
when it opens the same GivenForm in Model.
Open [Studio → BaseFrame → FormDB](http://localhost:3000/baseframe?study=formdb).
Select a Pillar to highlight its counterpart. Switch between **Record** and
**GDSL** to compare the declaration with its part of the TSJSON Program.
Select **Preview in Kernel** to compare all six IDs with the prepared Form.
Select another Pillar to inspect its returned ID. The seventh moment, Evaluation,
is still pending. Collect **Six Pillars** to check the graph independently.
Follow the Principle forward, cross from Morph to
Aspect, and traverse the Law backwards to Entity. **Correspondences** exposes
the reasons for the three links. **Form fields** inspects one part of Shape.

```ts
import { FormDB, formCall } from '@organon/logic';
import { BF } from '@organon/model';

const db = new FormDB(JSON.parse(text));
const contact = db.givenForm('supplier.contact');
const request = formCall('preview', {
  user: { username: 'studio' }, databaseId: 'formdb', program: db.program('supplier.contact'),
});
const query = BF.parseGql(
  'MATCH (s)-[r:CORRESPONDS_TO]->(t) RETURN s.name AS principle, t.name AS effect, r.reason AS reason',
  db.baseFrame(),
);
```

- `givenForm(id)` resolves all six records together. `graph()` exposes the
  logical graph. Keys are local to a Pillar and child IDs include their owner.
  The GivenForm links carry `givenForm` and `reason`. Match the same
  `givenForm` across hops when several declarations share a Pillar.
- The Form Engines can share one FormDB. A save replaces a complete record.
  The repository checks the proposed graph before advancing its local revision.
  A failed save leaves the previous graph available. Save with `JSON.stringify(db)`
  and reload with the constructor. Snapshots contain declarations, without
  runtime handlers, cache state or empirical Entity values.
- `program(id)` uses [Logic's GDSL schema](../src/schema/program.ts) to build
  the Program for `form_eval`. It projects field requirements, JSON validation
  descriptors, Context conditions and explicit `Morph.config.patterns`.
  The selected Application Form carries the six IDs in `specifications`.
  A preview of this example prepares `form.return` only. Its descriptive
  Morph and validation metadata do not implement email normalization.
- `baseFrame()` projects a detached copy of the cached Node and Link columns.
  A committed edit invalidates those columns. Call it again for a fresh snapshot.
  The inline transport accepts up to 1,000 rows per table and 256 characters
  per string. The Rust collector builds its KnowledgeGraph per request.
- A successful walk verifies the projected relationships. The Kernel owns
  [PureForm and evaluation](../../gds/src/form/program.rs). The six records
  describe the two triads of a GivenForm. They carry no evaluation verdict or
  HOL theorem.

### Six Pillar repositories

The [in-memory factories](../src/repository/pillars.ts) and the six
[Neo4j repositories](../src/repository/index.ts) use the flat representation
records. The local FormDB checks references across those records in a single
snapshot. A Neo4j save checks its own record and, for Shape, the fields in
each section. It does not synchronize a whole GivenForm automatically.

### SDSL and Model Data

Logic owns the GDSL schema, the six Pillars and the Program binding.
Model owns the [SDSL specification](../../model/src/sdsl/specification.ts)
and the [mapping to GDSL root shapes](../../model/src/sdsl/root-shapes.ts).
Use `FormDB` from `@organon/logic` for the six Pillars alone. For a snapshot
containing SDSL declarations, use [ModelFormDB](../../model/src/sdsl/formdb.ts)
from `@organon/model`. It extends the same repository, validates the SDSL
table and supplies the graph and Program projections. Existing combined
snapshots retain their JSON format.

A GivenForm can select one SDSL by ID. Model projects the specification as
Entity, Models and Features as Properties, and classification, engine intent
and ontology as Aspects. In BaseFrame, select **SDSL** to collect the path.

Shape owns its fields. The SDSL owns its Model, Feature and Plan declarations.
The GivenForm supplies the selection recorded on the `HAS_SDSL` link.
For example, `email` is a field on the Supplier Shape. The selected SDSL
declares a Feature named `supplier.email`. Their matching names establish
no binding. Changing the Feature leaves the Shape's validation rules intact.
Neither declaration instantiates [Content](../src/schema/content.ts).

Studio hosts the [SDSL editor](../../model/examples/studio/app/graphics/logic/sdsl.tsx)
as a Logic Widget at `/logic?view=sdsl`. Its controls come from
`FormDBSpecificationSchema`. Editing the declaration of `supplier.contact`
rebuilds a local ModelFormDB with the same six Pillars. Model validates
the SDSL and supplies its classification and qualified Feature names.
Logic checks the GivenForm and builds the GDSL Program. Model previews
the Data Model when requested. **Save locally** keeps the
SDSL in this browser. **Open in BaseFrame** uses that copy for graph queries
and Kernel preview. The installed Supplier Plugin and its records stay unchanged.

```cypher
MATCH (s:FormShape)-[r:HAS_SDSL]->(d:Entity)-[m:HAS_MODEL]->(p:Property)-[f:HAS_FEATURE]->(x:Property)
RETURN d.name AS specification, p.name AS model, x.name AS feature, x.required AS required
```

The GDSL selector `form.logic` names the governing SDSL. The Kernel reports
that declaration as a Program Feature with origin `sdsl`. The Application
Form carries the qualified Features such as `supplier.email`. Logic checks
the selected name, version and source position on preview and evaluation.
A stored specification enters a Program only when the GivenForm selects it.

For `studio.suppliers`, `requiresModelData: true` asks the SDK for a
[Record Repository declaration](../../model/src/sdsl/record-model.ts).
The [Studio Supplier Plugin](../../model/examples/studio/suppliers.ts)
uses that Species for its existing Generator. Models and Features determine
the Prisma schema. The editor checks the access Plans. The Plugin owns its
route, provider and initial rows. An absent or false flag skips the data
projection. Generating the schema applies no database migration.

The [Dataset ToolChain](../../gds/src/collections/dataset/lab/toolchain.rs)
also names an SDSL, Models and Features by ID. These IDs are candidates
for relating declarations to [Oculus](../../gds/src/collections/dataset/oculus.rs)
work. The current check covers the Form Server and BaseFrame. It does
not synchronize Dataset artifacts, SML Plans or execution history.

### Reflection at the Form service

Logic defines the [six references and sevenfold trace](../src/schema/form-trace.ts).
Supplying any of the six reserved keys in an Application Form binds all six.
The Kernel uses those IDs in its own decomposition. Programs without them
retain the generic Principle and the effects derived from the application
and its appearance.

For a selected FormDB declaration, the [Form service](../src/absolute/form/service.ts)
compares the returned trace with the submitted Program in selection order.
Preview reports `givenForms` with `monadic_evaluation` pending. Evaluation
uses the existing `proof.programForm.pre_eval.given_forms` evidence.
Studio also checks saved evaluations against the contract in the recording.
Agreement establishes which Pillars the Kernel used. The transitions, reasons
and facets remain in Logic. The Kernel still owns the return judgment.

### Compare Neo4j and BaseFrame

With Logic built and the local `tsjson_cli` available, run the opt-in check
from the repository root against the configured Neo4j database.

```sh
ORGANON_FORMDB_NEO4J=1 corepack pnpm --filter @organon/model exec vitest run test/formdb.test.ts
```

The test stages the example under a unique scope in one transaction, runs
the four Studio queries against Neo4j and Rust, and rolls back. Studio
continues to load its JSON declaration. No database reset is needed.

## Neo4j repository

FormDB (Neo4j) stores **Rational structure** - the blueprint/schema. The core structure (FormField, FormLayout, FormSection, FormAction) is **protected** and kept separate from AI-generated metadata.

Critical clarification (layering):
- **Entity in FormDB is not an empirical domain model.** It must not store the “Customer/Invoice/Product record” itself.
- Entity is a **transcendental appearance handle**: it carries principled linkage (`formId`), dialectical state (facets), and an operational interface (signature).
- Empirical particulars (e.g. `email`, `phone`, `amount`) live in the Model layer (Prisma/Postgres). FormDB may store only **references** (IDs) and **non-authoritative derived metadata**.

## Three Layers of Metadata

### 1. **FormTags** (Separate Nodes)
- **Storage**: Separate `:FormTag` nodes with `HAS_TAG` relationships
- **Structure**: `{ value: any, label: string }`
- **Purpose**: Simple categorization (e.g., "billing", "financial", "crm")
- **Isolation**: ✅ **Completely separate** from FormField/FormLayout structure
- **Use Case**: Filtering, grouping, search

```cypher
// Tags are separate nodes
(FormShape)-[:HAS_TAG]->(FormTag {value: "billing", label: "Billing"})
```

### 2. **Facets** (JSON Blob)
- **Storage**: Stored as JSON string in Neo4j node property
- **Structure**: `Record<string, unknown>` - free-form object
- **Purpose**: Non-authoritative metadata, UI hints, cached projections, derived flags
- **Isolation**: ✅ **Stored as JSON string** - doesn't affect Neo4j schema
- **Use Case**: 
  - Dialectical state (for Entity)
  - UI hints (`ui.*`, `calc.*`, `cache.*`)
  - Annotations that can be dropped/rebuilt
  - **Organic Unity** via references to Model/Prisma (never authoritative empirical records)

```typescript
// Stored as JSON string in Neo4j
props = {
  facets: JSON.stringify({
    dialecticState: {...},
    ui: { hints: [...] },
    cache: { version: 1 },
    // Optional bridge: references only (IDs/keys), not the empirical record
    modelRef: { system: 'model', kind: 'prisma', table: 'Customer', id: 'customer-123' }
  })
}
```

### 3. **Signatures** (JSON Blob)
- **Storage**: Stored as JSON string in Neo4j node property  
- **Structure**: `Record<string, unknown>` - operational interface
- **Purpose**: Capabilities/claims - what this form/entity can do
- **Isolation**: ✅ **Stored as JSON string** - doesn't affect Neo4j schema
- **Use Case**: Operational interface, capabilities, claims

```typescript
// Stored as JSON string in Neo4j
props = {
  signature: JSON.stringify({
    canSubmit: true,
    canDelete: false,
    operations: [...]
  })
}
```

## Core Structure (Protected)

The **core structure** is stored as proper Neo4j nodes/relationships:

```
FormShape (Rational - Substance)
  ├─ HAS_FIELD → FormField
  │   └─ HAS_OPTION → FormOption
  ├─ HAS_LAYOUT → FormLayout
  │   ├─ HAS_SECTION → FormSection
  │   │   └─ CONTAINS_FIELD → FormField
  │   └─ HAS_ACTION → FormAction
  └─ HAS_TAG → FormTag (separate, not part of core)
  ❌ NO facets/signature - Pure Substance

Entity (Empirical - Appearance)
  └─ formId: string (reference to FormShape)
  └─ facets: JSON string (dialectical state, UI hints, Model bridges)
  └─ signature: JSON string (operational interface)

Entity note:
- “Empirical” here means **appearance/instance-ness**, not “store the empirical dataset.”
- The Entity node is a **protocol-layer object**: it should not leak Particular model fields into the Universal layer.

Context (Reflective - Scope)
  └─ facets: JSON string (predicates, provenance, references)
  └─ signature: JSON string (contextual operations)
  └─ state: JSON string (runtime state)
  └─ entities: JSON string (entity references)
  └─ relations: JSON string (relation references)

Property (Reflective - Law)
  └─ facets: JSON string (law structure, invariants, mediation)
  └─ signature: JSON string (property operations)
  └─ HAS_TAG → Tag (categorization)

Aspect (Spectral - Relation)
  └─ facets: JSON string (spectrum, essential relations, appearing)
  └─ signature: JSON string (relational operations)

Morph (Ground - Transformation)
  └─ facets: JSON string (container, transformation)
  └─ signature: JSON string (transform operations)
  └─ composition: JSON string (pipeline/composite structure)
```

**Key Point**: `FormShape` does NOT have facets or signature - it's pure Rational structure (Substance). All other pillars (Entity, Context, Property, Aspect, Morph) have facets/signature for their dialectical roles and Organic Unity.

## How They're Stored in Neo4j

### FormShape Node (Pure Rational Structure)
```cypher
CREATE (fs:FormShape {
  id: "...",
  name: "...",
  title: "...",
  description: "...",
  // Core structure properties only
  // NO facets/signature - FormShape is pure structure
})
// Then create separate nodes for Fields, Layout, Tags
```

### Entity Node (Appearance)
```cypher
CREATE (e:Entity {
  id: "...",
  formId: "...",
  // Facets and Signature stored as JSON strings
  facets: '{"dialecticState": {...}, "ui": {...}, "prismaModelId": "..."}',
  signature: '{"canSubmit": true, "canDelete": false, ...}'
})
```

### Context Node (Reflection)
```cypher
CREATE (c:Context {
  id: "...",
  type: "...",
  // Facets and Signature stored as JSON strings
  facets: '{"predicates": {...}, "provenance": {...}, "formRef": "..."}',
  signature: '{"operations": [...]}',
  state: '{"...": "..."}',
  entities: '[...]',
  relations: '[...]'
})
```

### Property Node (Law)
```cypher
CREATE (p:Property {
  id: "...",
  type: "...",
  // Facets and Signature stored as JSON strings
  facets: '{"law": {...}, "invariants": [...], "mediates": {...}}',
  signature: '{"operations": [...]}',
  status: "...",
  meta: '{"...": "..."}'
})
```

### Aspect Node (Spectral Relation)
```cypher
CREATE (a:Aspect {
  id: "...",
  type: "...",
  // Facets and Signature stored as JSON strings
  facets: '{"spectrum": {...}, "essentialRelation": {...}, "appearing": {...}}',
  signature: '{"relationalOps": [...]}',
  status: "...",
  meta: '{"...": "..."}'
})
```

### Morph Node (Ground)
```cypher
CREATE (m:Morph {
  id: "...",
  type: "...",
  // Facets and Signature stored as JSON strings
  facets: '{"container": {...}, "transformation": {...}}',
  signature: '{"transformOps": [...]}',
  composition: '{"kind": "pipeline", "steps": [...]}',
  config: '{"...": "..."}',
  meta: '{"...": "..."}'
})
```

## Key Points

1. **FormField/FormLayout are protected** - stored as proper Neo4j nodes, not JSON
2. **Tags are separate nodes** - don't interfere with core structure
3. **Facets/Signatures are JSON blobs** - stored as strings, don't affect Neo4j schema
4. **Organic Unity** - Facets/Signatures can bridge to Model/Prisma models without touching FormDB structure

## Usage in Organic Unity

You can use Facets/Signatures to:
- Store references to Prisma model IDs
- Cache computed values from Model layer
- Store UI state that syncs with Model
- Bridge FormDB (Rational) ↔ Model (Empirical)

**Example:**
```typescript
// In Entity facets - bridge to Prisma
facets: {
  prismaModelId: "customer-123",  // Reference to Prisma Customer
  ui: {
    lastViewed: "2024-01-15",
    computedFields: {...}
  },
  cache: {
    relatedInvoices: ["inv-1", "inv-2"]  // Cached from Model queries
  }
}
```

## Facets/Signatures Across All Pillars

### The Complete Picture

**FormShape** (Rational - Substance)
- ❌ **NO facets/signature** - Pure structure, the essential blueprint
- **Role**: The Substance - the essential structure that defines what a form IS
- **Philosophy**: Pure noumenal structure, no accidental properties

**Entity** (Empirical - Appearance)
- ✅ **HAS facets/signature** - The Appearance of FormShape
- **Role**: The Effect of a Particular Shape - empirical instantiation
- **Philosophy**: "Essence as Thing is Appearance" - Entity is the appearance of FormShape
- **Facets**: Dialectical state, UI hints, Model/Prisma bridges, runtime metadata
- **Signature**: Operational interface (what this entity can do)

**Context** (Reflective - Scope)
- ✅ **HAS facets/signature** - Reflection on Form/Entity
- **Role**: Defines scope and conditions for dialectical logic
- **Philosophy**: Reflection on the horizontal (Form ↔ Entity)
- **Facets**: Predicates, provenance, entity/relation references
- **Signature**: Contextual operations

**Property** (Reflective - Law)
- ✅ **HAS facets/signature** - Law/Invariant as Middle Term
- **Role**: Mediates Entity ↔ Aspect, grounds laws/invariants
- **Philosophy**: Reflection on Context - the conditional genesis
- **Facets**: Law structure, invariants, mediation rules
- **Signature**: Property operations

**Aspect** (Spectral - Relation)
- ✅ **HAS facets/signature** - Spectral Theory of Relation
- **Role**: How essences appear in existence (spectrum of polarities)
- **Philosophy**: Essential relation as spectrum of appearing
- **Facets**: Spectrum, essential relations, appearing modes
- **Signature**: Relational operations

**Morph** (Ground - Transformation)
- ✅ **HAS facets/signature** - Ground = Shape + Context
- **Role**: Active unity that holds moments, enables transformation
- **Philosophy**: The Ground that unifies Shape and Context
- **Facets**: Container structure, transformation principles
- **Signature**: Transform/pipeline operations

## Philosophical Mapping: Substance & Appearance

### Hegel's Dialectic: Essence as Thing is Appearance

**FormShape = Substance** (The Essential)
- Pure rational structure
- No accidental properties
- The "what IS" - the essential blueprint
- Protected from runtime mutations

**Entity = Appearance** (The Effect)
- Empirical instantiation of FormShape
- The "what APPEARS" - the effect of a particular shape
- **Facets = Accidental Properties** to Shape's Substance
- Runtime games of persistent principled design
- Particular Design artifacts

### The Dialectical Unity

```
FormShape (Substance - Essential)
    ↓ (causation)
Entity (Appearance - Effect)
    ↓ (reflection)
Context (Reflection on Form/Entity)
    ↓ (grounding)
Property (Law/Invariant)
    ↓ (spectral)
Aspect (Relation Appearance)
    ↓ (ground)
Morph (Transformation)
```

**Key Insight**: Facets handle **Accidental Properties** to Shape's **Substance**. Entity is the **Appearance** of FormShape as the **Effect** of a Particular Shape. This is "Essence as Thing is Appearance" - the noumenal structure (FormShape) manifests as phenomenal appearance (Entity) through facets.

## Summary

✅ **FormShape is pure Substance**: No facets/signature - just Rational structure (Fields, Layout, Tags)  
✅ **All other Pillars have facets/signature**: Entity, Context, Property, Aspect, Morph all store accidental properties  
✅ **Entity = Appearance**: Facets/Signatures enable "runtime games of persistent principled design"  
✅ **Tags are separate**: FormTag nodes don't interfere with core structure  
✅ **Clean separation**: 
   - FormShape (Rational/Substance) = Pure structure, no accidental properties
   - Entity (Empirical/Appearance) = Has facets/signature for Model integration + dialectical state
   - Context/Property/Aspect/Morph = All have facets/signature for their dialectical roles
   - Tags = Separate nodes for categorization

**Your FormField/FormLayout are completely protected from AI-generated metadata!**

**Facets enable "Particular Design artifacts" - runtime games of persistent principled design where accidental properties attach to essential structure without corrupting the Substance.**

