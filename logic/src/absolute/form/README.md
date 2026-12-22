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

The [port adapters](../core/kernel-session.ts) support authored mock replies,
opt-in recording and ordered replay. Recording retains full requests and replies
in memory. Review the trace for private data before persisting it. A replay
requires matching requests and cannot execute a live fallback. The generated
API identifies the current source as live, mock, replay or unknown. A replay
does not establish a new Kernel judgment.

From the workspace root, regenerate the TypeScript library and exercise live
preview followed by replay with these commands.

```bash
corepack pnpm exec tsx --tsconfig model/examples/tsconfig.json model/generate-agent.ts
corepack pnpm exec tsx --tsconfig model/examples/tsconfig.json model/examples/app-frame-preview.ts
```
