import { describe, expect, it, vi } from 'vitest';
import { GdsTsjsonRequestSchema } from '@organon/logic';
import { BF, DF } from '../src';
import { initialScript } from '../src/sdsl/baseframe/script';
import { inspectorReads } from '../examples/studio/app/api.generated';
import { StudioMonitor } from '../examples/studio/app/model/monitor';
import { studioApi } from '../examples/studio/app/model/plugin-api';

const { node, matching, outgoing, incoming, knowledge_graph, gql_col, gql_return } = BF;
const { tbl_def, str } = DF;
const nodes = tbl_def({
  id: str(['t1', 't2', 'run']), label: str(['Token', 'Token', 'Lemma']), form: str(['runs', 'ran', 'run']),
});
const links = tbl_def({
  id: str(['a', 'b', 'c']), source: str(['t1', 't1', 't2']), target: str(['run', 'run', 'run']),
  kind: str(['HAS_LEMMA', 'HAS_LEMMA', 'HAS_LEMMA']),
});
const graph = knowledge_graph(nodes, links);
const path = matching(node('t').with_label('Token'), [
  outgoing('r', node('m').with_label('Lemma')).with_type('HAS_LEMMA'),
]);
const program = gql_return(graph, path, gql_col('t', 'form').alias('token'),
  gql_col('r', 'id').alias('link'), gql_col('m', 'form').alias('lemma'));
const output = {
  table: {
    columns: BF.schemaOf(program).map(field => ({ ...field, nulls: 0, distinct: 1 })),
    rows: [{ token: 'ran', link: 'c', lemma: 'run' }],
    plan: { authored: 'SELECT', optimized: 'SELECT' },
  },
  bindings: [{ t: 't2', r: 'c', m: 'run' }],
};

describe('BaseFrame Plugin', () => {
  it('shares DataFrame tables across the TypeScript DSL, editor and Plugin API', async () => {
    const api = studioApi();
    const reads = inspectorReads(api);
    expect(reads.has('baseframe.collect')).toBe(true);
    expect(await reads.get('baseframe.compile')!({ script: initialScript })).toEqual(program);
    expect(BF.parseScript(initialScript)).toEqual(program);
    expect(BF.notation(program)).toContain('MATCH (t:Token)-[r:HAS_LEMMA]->(m:Lemma)');
    expect(BF.schemaOf(program).map(c => c.name)).toEqual(['token', 'link', 'lemma']);
    expect(() => knowledge_graph(DF.filter(nodes, DF.col('id').eq('t1')))).toThrow(/inline/);
  });

  it('supports isolated Nodes and a two-hop path back to the bound Token', () => {
    const start = node('t').with_label('Token').with_identity('t1');
    const result = BF.parseScript(`
      const n = tbl_def({ id: str(['t1']), label: str(['Token']) });
      const g = knowledge_graph(n);
      const p = matching(node('t').with_label('Token').with_identity('t1'));
      gql_return(g, p, gql_col('t','id').alias('id'));
    `);
    expect(result.links).toEqual([]);
    expect(result.path).toEqual(matching(start));
    const walk = matching(start, [outgoing('r', node('m')), incoming('s', node('t'))]);
    const roundTrip = gql_return(graph, walk, gql_col('s', 'id').alias('second'));
    expect(BF.notation(roundTrip)).toContain('-[r]->(m)<-[s]-(t)');
  });

  it('reads GQL against the same graph as the BF script, including reverse walks and quoted ids', () => {
    expect(BF.parseGql(BF.notation(program), graph)).toEqual(program);
    const walk = BF.parseGql(`match (t:Token {id: 't1'})-[r:HAS_LEMMA]->(m)<-[s]-(t)
      return t.form as token, r.id, s.id;`, graph);
    expect(walk.path).toEqual(matching(node('t').with_label('Token').with_identity('t1'), [
      outgoing('r', node('m')).with_type('HAS_LEMMA'), incoming('s', node('t')),
    ]));
    expect(walk.returns.map(p => p.alias)).toEqual(['token', 'r_id', 's_id']);
    expect(BF.parseGql(BF.notation(walk), graph)).toEqual(walk);
    expect(BF.parseGql('MATCH (t:Token) RETURN t', graph).returns)
      .toEqual([{ variable: 't', property: 'id', alias: 't' }]);
    const anonymous = BF.parseGql('MATCH (edge1)-[:HAS_LEMMA]->(m) RETURN edge1, m', graph);
    expect(anonymous.path.links[0].variable).toBe('edge2');
  });

  it('refuses invalid GQL locally and never binds a projection to an anonymous Link by accident', () => {
    for (const source of [
      'MATCH (t) RETURN t.missing', 'MATCH (t) RETURN t, t',
      'MATCH (t)-[]->(m) RETURN edge1', 'MATCH (t)-[]->(m)-[]->(p)-[]->(q) RETURN t',
      'MATCH (t {id: 123}) RETURN t', 'MATCH (t) RETURN t; MATCH (m) RETURN m',
      'MATCH (t) DELETE t', 'MATCH (t) RETURN t,', 'MATCH (t) RETURN count(t)',
    ]) expect(() => BF.parseGql(source, graph)).toThrow();
    expect(() => BF.parseGql('MATCH (t)\nWHERE true RETURN t', graph)).toThrow(/Line 2/);
  });

  it('rejects bad endpoints, duplicate names, arbitrary code and oversized walks before dispatch', async () => {
    const run = vi.fn();
    const api = studioApi({ kernel: { name: 'test', run } });
    for (const invalid of [
      initialScript.replace('target: str(["run"', 'target: str(["bad"'),
      initialScript.replace('["t1", "t2", "run"]', '["t2", "t2", "run"]'),
      initialScript.replace('alias("lemma")', 'alias("link")'),
      initialScript.replace('gql_col("t", "form")', 'gql_col("t", "missing")'),
      initialScript + 'process.exit()',
      'const n = eval("x");',
    ]) await expect(api.baseframe.compile({ script: invalid })).rejects.toThrow();
    const hop = path.links[0];
    for (const hops of [[hop, hop], [hop, hop, hop], [{ ...hop, variable: 't' }]]) {
      await expect(api.baseframe.collect.fromJson({ ...program, path: { ...path, links: hops } })).rejects.toThrow();
    }
    expect(run).not.toHaveBeenCalled();
  });

  it('holds, steps and replays a validated Collections query', async () => {
    const run = vi.fn(async () => ({ ok: true, output }));
    const monitor = new StudioMonitor();
    const api = studioApi({ monitor, kernel: { name: 'test', mode: 'live', run } });
    monitor.control('pause');
    const pending = api.baseframe.collect(program);
    const [held] = monitor.state().calls;
    expect(held).toMatchObject({ status: 'held', model: 'gds.collections.baseframeCollect' });
    expect(GdsTsjsonRequestSchema.parse(monitor.detail(held.key)!.run.request.input))
      .toMatchObject({ op: 'baseframeCollect', program });
    expect(run).not.toHaveBeenCalled();
    monitor.control('step');
    expect(await pending).toMatchObject({ ok: true, output });
    expect(monitor.detail(held.key)?.trace).toHaveLength(2);
    monitor.control('resume');
    expect(await monitor.control('replay', held.key)).toEqual({ ok: true, output });
    expect(run).toHaveBeenCalledOnce();
  });

  it('refuses a stale projection or a path bound to the wrong source', async () => {
    const run = vi.fn()
      .mockResolvedValueOnce({ ok: true, output: { ...output, bindings: [{ t: 't1', r: 'c', m: 'run' }] } })
      .mockResolvedValueOnce({ ok: true, output: { ...output, bindings: [{ t: 't1', r: 'a', m: 'run' }] } })
      .mockResolvedValueOnce({ ok: true, output: { ...output, bindings: [] } });
    const api = studioApi({ kernel: { name: 'test', run } });
    await expect(api.baseframe.collect(program)).rejects.toThrow(/Link binding/);
    await expect(api.baseframe.collect(program)).rejects.toThrow(/Projection/);
    await expect(api.baseframe.collect(program)).rejects.toThrow(/binding per result/);
  });
});
