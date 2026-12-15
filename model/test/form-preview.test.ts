import { expect, it } from 'vitest';
import { FormPreviewResponse, formPreviewContext, previewForm } from '../src/sdsl/form-preview';

const plan = {
  version: 1, operator: 'form_server.prepare', state: 'ready_for_evaluation',
  linkedFormId: 'linked-form-test', selectedForms: ['Contact'],
  logicBinding: { name: 'MVC', version: '1', sourceFeature: { origin: 'sdsl', index: 0 } },
  task: {
    graphName: 'contacts', nodeCount: 4, relationshipCount: 3,
    outputGraphName: null, stages: ['pipeline::GraphFrameSeed', 'pipeline::GraphFrameCompute'],
    outputs: ['graphframe.compute.result'],
    gdsl: { version: 1, componentCount: 1, components: [
      { index: 0, component: 'pagerank', mode: 'stream', intension: null, requires: [] as number[] },
    ] },
  },
};
const input = {
  user: { username: 'astra' }, databaseId: 'demo', graphName: 'contacts',
  facade: 'form_eval', op: 'evaluate', program: { morph: { patterns: ['algo.pagerank'] } },
};

it('always previews even when given an evaluation request and records only the plan', async () => {
  const preview = await previewForm({
    name: 'test',
    async run(request) {
      expect(request.model.id).toBe('gds.form_eval.preview');
      expect(request.input).toEqual({ ...input, op: 'preview' });
      return { ok: true, output: { ...plan, opInputs: { private: true } } };
    },
  }, input);
  expect(preview).toEqual(plan);
  expect(input.op).toBe('evaluate');
  expect(formPreviewContext(preview).facts).toEqual([
    expect.objectContaining({ type: 'form.Preview', provenance: 'observed', value: plan }),
  ]);
});

it('can describe the selected graph without a task and checks the task against it', () => {
  const graph = { name: 'contacts', nodes: 4, links: 3 };
  const response = { ok: true, op: 'preview', data: { ...plan, graph, task: null } };
  expect(FormPreviewResponse.parse(response).data.graph).toEqual(graph);
  expect(FormPreviewResponse.safeParse({ ...response, data: { ...plan, graph } }).success).toBe(true);
  for (const other of [null, { ...graph, links: 4 }, { ...graph, name: 'other' }]) {
    expect(FormPreviewResponse.safeParse({ ...response, data: { ...plan, graph: other } }).success).toBe(false);
  }
});

it('distinguishes graph-free readiness from a job and rejects invalid dependencies', () => {
  const response = { ok: true, op: 'preview', data: { ...plan, task: null } };
  expect(FormPreviewResponse.parse(response).data.task).toBeNull();
  expect(FormPreviewResponse.safeParse({ ...response, op: 'evaluate' }).success).toBe(false);
  const cycle = structuredClone(plan);
  cycle.task.gdsl.components[0].requires = [0];
  expect(FormPreviewResponse.safeParse({ ...response, data: cycle }).success).toBe(false);
});

it('returns the Kernel refusal without retrying as an evaluation', async () => {
  const port = { name: 'test', async run() {
    return { ok: false, error: { message: 'graph not found' } };
  } };
  await expect(previewForm(port, input)).rejects.toThrow('graph not found');
});
