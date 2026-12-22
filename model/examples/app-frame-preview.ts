// Run at the workspace root with
// pnpm exec tsx --tsconfig model/examples/tsconfig.json model/examples/app-frame-preview.ts
import assert from 'node:assert/strict';
import { exampleSession, openKernelSession } from '../../logic/examples/src/gds/_tsjson';
import { recordKernel, replayKernel } from '@organon/logic';
import { createAgentApi } from '../src/sdsl/agent.generated';
import { formPreviewContext } from '../src/sdsl/form-preview';
import { TaskSnapshotSchema } from '../src/sdsl/task-snapshot';

const kernel = openKernelSession();
try {
  const graphName = 'preview-contacts';
  const seed = await kernel.run({
    model: { id: 'gds.graph_store.put' },
    input: {
      ...exampleSession, facade: 'graph_store', op: 'put', graphName,
      snapshot: {
        nodes: [0, 1, 2],
        relationships: [{ type: 'CONTACT', source: 0, target: 1 }],
      },
    },
  });
  if (!seed.ok) throw seed.error;

  // Ask for prediction first. The Kernel finds the model dependency.
  const input = {
    ...exampleSession, graphName,
    program: {
      gdsl: { name: 'form.program', attributes: { 'form.logic': 'MVC' } },
      sdsl: [{ name: 'MVC', version: '1' }],
      applicationForms: [{ name: 'Contact', features: ['email: string'] }],
      morph: { patterns: [
        'procedure.node_classification.predict',
        'procedure.node_classification.train',
      ] },
    },
    opInputs: {
      'node_classification.train': { pipeline: 'clusters', modelName: 'groups' },
      'node_classification.predict': { modelName: 'groups' },
    },
  };
  const recording = recordKernel(kernel);
  const live = await createAgentApi(recording).form.preview(input);
  if (!live.ok) throw live.error;
  assert.equal(live.source.mode, 'live');
  const replay = replayKernel(JSON.parse(JSON.stringify(recording.trace())));
  const repeated = await createAgentApi(replay).form.preview(input);
  if (!repeated.ok) throw repeated.error;
  assert.equal(repeated.source.mode, 'replay');
  assert.deepEqual(repeated.output, live.output);
  assert.equal(replay.remaining, 0);
  console.log('Same Form preview', live.source, repeated.source);
  const preview = live.output;
  const components = preview.task?.gdsl.components;
  assert.deepEqual(components?.map(call => call.index), [1, 0]);
  assert.deepEqual(components?.[1].requires, [1]);
  console.log(JSON.stringify(formPreviewContext(preview).facts[0], null, 2));

  const snapshot = await kernel.run({
    model: { id: 'gds.task.snapshot' }, input: { op: 'task.snapshot' },
  });
  if (!snapshot.ok) throw snapshot.error;
  assert.equal(TaskSnapshotSchema.parse(snapshot.output).jobs.length, 0);
  console.log('TaskDaemon has no jobs. No model was trained.');
} finally {
  kernel.close();
}
