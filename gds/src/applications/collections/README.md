# Collections Application

The [Application Server adapter](../services/collections_dispatch.rs) supplies the
caller, database, Dataset service and a lazy graph lookup to [CollectionsApplication](mod.rs).
The three paths share the `collections` facade over TSJSON and REST.

| Path | Input | What it can access |
| --- | --- | --- |
| [DirectCollect](direct/mod.rs) | An inline Frame program | Only the data and operations in that request |
| [GraphFrame](graph/mod.rs) | A graph command | The selected graph and any named result in this database |
| [Dataset](dataset/mod.rs) | A typed operation config | The selected user's Dataset catalog and compilation workspace for this database |

DirectCollect can run without opening a catalog. A missing or invalid Frame
program returns the corresponding Frame error. A failed Frame cannot fall
through to a Dataset operation. Dataset operations can still register, load,
inspect and remove tables, compile and materialize GDSL, and evaluate Features.
The existing `datasetCompilePipeline` placeholder still returns `UNSUPPORTED_OP`.

The [GraphFrame DSL](../../collections/graphframe/commands/README.md) implements
graph operations. Collections resolves the source and publishes a returned frame
only after the command succeeds. Form manages graph names.

## Follow a Studio call

1. The [Studio Plugin](../../../../model/examples/studio/metaframe.ts) declares
   compile and collect operations. The [Studio server](../../../../model/examples/studio/app/server/plugin-api.ts)
   supplies the server's scope and the monitored Kernel port.
2. The [generated Agent API](../../../../model/src/sdsl/agent.generated.ts)
   binds the port. The [common collector](../../../../model/src/execution/direct-collect.ts)
   validates the input, invokes the Kernel and validates the reply.
   Each Frame verifies its result against the submitted program.
3. The [generated Rust routes](direct/mod.rs) select a typed collector.
   [Shared decoding](direct/collect.rs) deserializes the program and formats the response.
   The [MetaFrame collector](direct/metaframe.rs) builds and materializes the
   Model, Features and Plan. Its admission record comes from the Kernel.

All five Frames use DirectCollect. [LogicFrame](direct/logicframe.rs) interprets
a realized document Feature as a unary relation and evaluates quantified claims.
[GraphFrame](direct/graphframe.rs) builds a temporary graph from a topology
snapshot and streams relationships by type. The named [GraphFrame commands](graph/mod.rs)
remain separate and can reuse catalog state.

## Collect a Component or one of its moments

The same [Direct Collect implementation](direct/component.rs) serves all nine
Components. Each operation selects its owner. An empty program returns its
whole declaration with two axes and all three local moments. In the
[interactive guide](../../../doc/concept-api/README.md), compare **Whole
Component** (`{}`) with **Concept as such** (`{ moment: 'concept' }`).

```ts
const { corpus } = agent.collections.logicframe;
const whole = await corpus.collect({ ...scope, program: {} });
const judgment = await corpus.collect({
  ...scope, program: { moment: 'judgment' },
});
```

For Corpus, `coordinate` is `MA`. Its `frameAxis` is Node · Model · Corpus
and its `componentAxis` is Corpus · Language · Logic. The third axis lives
in `moments`. Selecting `judgment` returns `MAU`, its question and the
names of the Object tables that bear on it. The matching schemas appear
once in `tables`.

The optional `moment` accepts `concept`, `judgment` or `syllogism`.
Combine it with `field` to find relevant declarations or with `table`
to select one of them. For example, Feature's Syllogism consults
`dependencies`. Selecting that table with `moment: 'concept'` returns
`INVALID_FEATURE`.

Supply `table` and `input` to validate an inline table before filtering
or projecting its rows. Selecting a moment by itself returns declarations.
It performs no admission, inference or proof. For a typed object saved in
a Dataset, use the Rust
[`FrameFolder::collect` reader](../../../doc/DIRECTORY.md#what-does-a-component-declare-and-what-has-it-stored).

The Agent can call the same method independently of Studio.

```ts
import { createAgentApi, DF } from '@organon/model';

const agent = createAgentApi(port);
const program = DF.tbl_def({ score: DF.i64([8, 13]) });
const result = await agent.collections.dataframe.collect({ ...scope, program });
```

The trusted host supplies `port` and `scope` (user and database). A fresh CLI
process can execute the inline program. To reuse an in-memory compilation,
use one Application Server or one CLI session.

## Change a Frame or Component operation

Start with the [Logic declarations](../../../../logic/src/schema/collections.ts).
A registration pairs a Zod call schema with its result schema. Its key names
the Agent method group and the Rust module. DirectCollect addresses use
`owner.method`. A Frame owns `baseframe.collect`. A Component owns
`language.tokenize`, even when reached through `collections.logicframe.language.tokenize`.
TSJSON requests and replies carry the same `op`. REST uses that entire name
as one path segment, for example `/v0.3/collections/language.tokenize`.
The generator emits the Agent methods and Rust routes only.
Rust program types, bounds and execution, TypeScript semantic checks, and
Studio graphics remain handwritten. Keep the Rust and Zod validation tests
in sync when the program shape changes.

From the repository root, rebuild Logic and run the generator after editing
declarations. The checked-in Rust routes allow Cargo to build independently.

```sh
corepack pnpm --filter @organon/logic run build
node_modules/.bin/tsx model/generate-agent.ts
node_modules/.bin/tsx model/generate-agent.ts --check
node_modules/.bin/tsx model/examples/studio.ts check
cargo test --locked -p gds --lib applications::collections
cargo test --locked -p gds --test dataframe_tsjson --test baseframe_tsjson --test metaframe_tsjson --test logic_graph_tsjson
cargo test --locked -p gds --test language_tsjson --test corpus_tsjson
```
