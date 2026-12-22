# GDSL Form services

Kernel Logic serves the [Reflective Logic Components](../../relative/form/README.md).
The target here is conceptual validity. A Component can inspect its proposal,
compare it with the returned evidence and submit a revision. The Kernel
retains responsibility for execution and judgment.

## PureForm and Program

In Organon's vocabulary, PureForm is the Being or Appearance of Absolute Form.
The Rust [FormShape](../../../../gds/src/form/program.rs) manifests the
PureForm principle. The [Form VM](../../../../gds/src/form/vm.rs) holds that
principle invariant through the projection of particular Application Forms.

The [TypeScript schemas](../../schema/program.ts) distinguish the principle
from the Program that carries it. A Component can inspect both without
opening a Kernel session.

```ts
import { formCall, PureFormSchema } from '@organon/logic';

const input = {
  user: { username: 'example' },
  databaseId: 'demo',
  program: {
    gdsl: { name: 'form.program', attributes: { 'form.logic': 'MVC' } },
    sdsl: [{ name: 'MVC', version: '1' }],
    shape: { required_fields: ['email'] },
    context: { conditions: ['normalized'] },
    morph: { patterns: ['form.return'] },
  },
};

const principle = PureFormSchema.parse(input.program);
const request = formCall('preview', input);
```

`principle` exposes Shape, Context and Morph. The TSJSON request retains the
GDSL and SDSL bindings. Preview can be graph-free. Evaluation requires a
graph name. Form preparation decides whether a given Program needs graph work.

## Service and return

[createFormService(port)](service.ts) binds the five operations of the
[Form Server dispatcher](../../../../gds/src/applications/services/form_dispatch.rs).
`catalog` reads the current resources, `saveCatalog` explicitly saves the
owner's snapshot and `savedCatalog` reads a saved record. `preview` prepares
a Program. `evaluate` runs it and returns the evidence.

[Model's Generator](../../../../model/src/generator/agent.ts) emits the
[Agent library](../../../../model/src/sdsl/agent.generated.ts) from this
operation vocabulary. Model supplies a [reading of each result](../../../../model/src/sdsl/agent-operation.ts).
An accepted TSJSON exchange, a successful job and a satisfied return judgment
are three distinct claims. The [Contact example](../../../../model/examples/contact-referrals.ts)
checks an evaluation whose job succeeds while the required Dataset evidence is missing.

## Kernel Control Monitor

The [monitor](../core/kernel-monitor.ts) is an opt-in `KernelPort` in Absolute
Logic. Each instance wraps one live port, authored mock or replay. Pass that
instance to `createLogicApi` or the generated `createAgentApi`. Both see the
same port name and mode. The monitor observes requests that reach the port.
Local Form validation happens before submission, and Agent interpretation
happens after the reply.

This example holds a preview, inspects the proposed Program and releases
one call. It uses the `input` from the PureForm example above.

```ts
import { createLogicApi, mockFormKernel, recordKernel, replayKernel } from '@organon/logic';

const scenario = mockFormKernel('contact-requires-graph', {
  preview: (call, occurrence) => ({
    ok: false,
    error: { code: 'NO_GRAPH', message: 'Select a graph', database: call.databaseId, occurrence },
  }),
});
const { kernel, form } = createLogicApi(recordKernel(scenario));
const stop = kernel.subscribe(run => console.log(run.runId, run.mode, run.status));
kernel.pause();
const pending = form.preview(input);
const [held] = kernel.history({ status: 'held' });
console.log(held.request);
kernel.step();
await pending;
stop();

const events = kernel.trace(held.runId);
const replay = recordKernel(replayKernel(events));
await createLogicApi(replay).form.preview(input);
console.log(replay.history()[0].origin); // Original mock name, mode, trace id and run id
```

An authored Form response can be a fixed reply or a handler. The occurrence
counter starts at one for each operation in each scenario. Missing operations
throw. For other Kernel models use `mockKernel(respond, name)`, which receives
the full `KernelRunRequest`. Neither mock nor replay can fall through to a
live adapter. A replay repeats recorded evidence without issuing a new judgment.

| Control | Effect |
| --- | --- |
| `pause()`, `step()`, `resume()` | Hold new requests, dispatch the oldest held request, or release the queue in order. Already running work continues. |
| `cancel(runId, reason)` | Reject a held call before dispatch. Returns false once dispatched. |
| `history({ modelId, status })` | Inspect detached snapshots in submission order. Both filters are optional. |
| `subscribe(observer)` | Receive transitions until unsubscribed. Observer errors increment `observerFailures` without changing execution. |
| `trace(runId)`, `trace()` | Export one completed exchange or all exchanges as paired JSON events. Incomplete selections throw. |
| `clear()` | Release recorded payloads once all calls settle. Run ids continue increasing. |

The terminal states `returned` and `refused` describe the port's `ok` flag.
`threw` and `cancelled` produce exception events. Replay rejects those calls
with the recorded error name and message. Request mismatches leave the
replay cursor unchanged.

**Traces contain full requests and replies.** The monitor keeps them in
memory until cleared or discarded. Review payloads and error messages for
private data before sharing or persisting them.

From the workspace root, regenerate the TypeScript library and exercise live
preview followed by replay with these commands.

```bash
corepack pnpm exec tsx --tsconfig model/examples/tsconfig.json model/generate-agent.ts
corepack pnpm exec tsx --tsconfig model/examples/tsconfig.json model/examples/app-frame-preview.ts
```
