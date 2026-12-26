import { expect, it, vi } from 'vitest';
import { GdsTsjsonRequestSchema } from '@organon/logic';
import { GF, LF } from '../src';
import { inspectorReads } from '../examples/studio/app/api.generated';
import { StudioMonitor } from '../examples/studio/app/server/monitor';
import { studioApi } from '../examples/studio/app/server/plugin-api';

const logic = LF.logic_frame(['🌐', 'café'], 1).evaluate(['exists x.Long(x)', 'all x.Long(x)']);
const judgment = {
  rows: [
    { id: 'doc/0', text: '🌐', length: 1, long: false },
    { id: 'doc/1', text: 'café', length: 4, long: true },
  ],
  claims: [{ formula: 'exists x.Long(x)', truth: true }, { formula: 'all x.Long(x)', truth: false }],
};
const links = GF.graph_frame([10, 20], [
  GF.edge(10, 20, 'A'), GF.edge(20, 10, 'B'), GF.edge(10, 20, 'A'),
]);
const graph = links.stream_relationships(['A']);
const edge = { sourceNodeId: 10, targetNodeId: 20, relationshipType: 'A' };
const stream = { nodeCount: 2, rows: [edge, edge] };

it('exposes the same LF and GF programs in the typed DSL and the generated inspector', async () => {
  const reads = inspectorReads(studioApi());
  expect(await reads.get('logicframe.compile')!({
    script: 'logic_frame(["🌐", "café"], 1).evaluate(["exists x.Long(x)", "all x.Long(x)"])',
  })).toEqual(logic);
  const script = 'graph_frame([10, 20], [edge(10,20,"A"),edge(20,10,"B"),edge(10,20,"A")]).stream_relationships()';
  expect(await reads.get('graphframe.compile')!({ script })).toEqual(links.stream_relationships());
  expect(() => GF.parseScript(script + '; extra()')).toThrow();
  expect(() => LF.parseScript(LF.initialScript.replace('all x.Long', 'all x.Other'))).toThrow();
});

it('rejects malformed snapshots, unbounded domains and unsupported formulas before dispatch', async () => {
  const run = vi.fn(async () => ({ ok: false }));
  const api = studioApi({ kernel: { name: 'test', mode: 'live', run } });
  for (const nodes of [[10], [10, 20, 10], [-1, 10, 20], Array.from({ length: 257 }, (_, i) => i)]) {
    await expect(api.graphframe.collect.fromJson({ ...graph, snapshot: { ...graph.snapshot, nodes } })).rejects.toThrow();
  }
  await expect(api.logicframe.collect.fromJson({ ...logic, documents: [] })).rejects.toThrow();
  await expect(api.logicframe.collect.fromJson({ ...logic, formulas: ['all x.Other(x)'] })).rejects.toThrow();
  expect(run).not.toHaveBeenCalled();
});

for (const [name, program, output] of [
  ['logicframe', logic, judgment], ['graphframe', graph, stream],
] as const) {
  it('holds, steps and replays the generated ' + name + ' call', async () => {
    const monitor = new StudioMonitor();
    const run = vi.fn(async () => ({ ok: true, output }));
    const api = studioApi({ monitor, kernel: { name: 'test', mode: 'live', run } });
    monitor.control('pause');
    const pending = inspectorReads(api).get(name + '.collect')!(program);
    const [held] = monitor.state().calls;
    expect(held).toMatchObject({ status: 'held', model: 'gds.collections.' + name + '.collect' });
    expect(GdsTsjsonRequestSchema.parse(monitor.detail(held.key)!.run.request.input))
      .toMatchObject({ op: name + '.collect', program });
    expect(run).not.toHaveBeenCalled();
    monitor.control('step');
    expect(await pending).toMatchObject({ ok: true, output });
    monitor.control('resume');
    expect(await monitor.control('replay', held.key)).toEqual({ ok: true, output });
    expect(run).toHaveBeenCalledOnce();
  });
}

it('checks the interpretation and the directed edge multiset before showing results', async () => {
  function api(output: unknown) {
    return studioApi({ kernel: { name: 'test', mode: 'live', run: async () => ({ ok: true, output }) } });
  }
  await expect(api({ ...judgment, claims: judgment.claims.slice().reverse() }).logicframe.collect(logic)).rejects.toThrow(/claim/);
  await expect(api({ ...judgment, rows: judgment.rows.slice(1) }).logicframe.collect(logic)).rejects.toThrow(/domain/);
  await expect(api({ ...stream, rows: [edge] }).graphframe.collect(graph)).rejects.toThrow(/Incomplete/);
  await expect(api({ ...stream, rows: [edge, { ...edge, sourceNodeId: 20, targetNodeId: 10 }] }).graphframe.collect(graph))
    .rejects.toThrow(/Unexpected/);
});
