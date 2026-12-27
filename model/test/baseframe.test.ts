import { describe, expect, it, vi } from 'vitest';
import { GdsTsjsonRequestSchema } from '@organon/logic';
import { BF, DF } from '../src';
import { initialScript } from '../src/sdsl/baseframe/script';
import { inspectorReads } from '../examples/studio/app/api.generated';
import { StudioMonitor } from '../examples/studio/app/server/monitor';
import { studioApi } from '../examples/studio/app/server/plugin-api';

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

  it('round-trips longer fixed chains and enforces the inline depth bound', () => {
    const chain = (count: number) => 'MATCH (n0)' +
      Array.from({ length: count }, (_, i) => '-[e' + i + ']->(n' + (i + 1) + ')').join('') + ' RETURN n0';
    const longest = BF.parseGql(chain(8), graph);
    expect(BF.parseGql(BF.notation(longest), graph)).toEqual(longest);
    expect(() => BF.parseGql(chain(9), graph)).toThrow(/8 hops/);
    expect(BF.Program.safeParse({ ...longest, path: { ...longest.path,
      links: [...longest.path.links, outgoing('extra', node('n9')).pattern] } }).success).toBe(false);
  });

  it('compiles the same WHERE comparisons from typed BF, a script and GQL', () => {
    const { gql_where } = BF;
    const filtered = gql_where(path, gql_col('t', 'form').ne(gql_col('m', 'form')), gql_col('r', 'kind').eq('HAS_LEMMA'));
    const expected = { ...program, path: filtered };
    const script = initialScript.replace('const result = gql_return(graph, path,', `
      const selected = gql_where(path,
        gql_col("t", "form").ne(gql_col("m", "form")),
        gql_col("r", "kind").eq("HAS_LEMMA"),
      );
      const result = gql_return(graph, selected,`);
    expect(BF.parseScript(script)).toEqual(expected);
    expect(BF.parseGql(BF.notation(expected), graph)).toEqual(expected);
    expect(BF.notation(expected)).toContain('WHERE t.form <> m.form AND r.kind = "HAS_LEMMA"');
    expect(path.where).toBeUndefined();
    expect(() => BF.parseScript(script.replace('.ne(', '.constructor('))).toThrow(/Unknown comparison/);
  });

  it('checks scope, types and limits before sending WHERE to the Kernel', () => {
    const source = { ...graph, nodes: [...graph.nodes, { name: 'count', ...DF.i64([3, null, 1]) }] };
    const read = (predicate: string) => BF.parseGql('MATCH (t)-[]->(m) where ' + predicate + ' RETURN m', source);
    for (const op of ['=', '<>', '<', '<=', '>', '>=']) {
      const p = read('t.count ' + op + ' m.count and t.count >= 0.5');
      expect(BF.parseGql(BF.notation(p), source)).toEqual(p);
    }
    expect(read('t.count = null').path.where?.[0].right).toBeNull();
    for (const bad of ['t.count = "3"', 't.form = m.count', 't.form > "a"', 't.count < null',
      't.missing = m.form', 'edge1.id = t.id', 't.id = edge1.id', 't.id = m', 't.id == m.id',
      't.id = m.id OR true', 't.id = m.id AND', Array(9).fill('t.id = m.id').join(' AND ')]) {
      expect(() => read(bad), bad).toThrow();
    }
  });

  it('checks WHERE against the returned bindings even on unprojected fields', async () => {
    const api = studioApi({ kernel: { name: 'test', run: vi.fn(async () => ({ ok: true, output })) } });
    const select = (op: '=' | '<>') => ({ ...program,
      path: BF.gql_where(path, gql_col('t', 'label').compare(op, gql_col('m', 'label'))) });
    await expect(api.baseframe.collect(select('<>'))).resolves.toMatchObject({ ok: true });
    await expect(api.baseframe.collect(select('='))).rejects.toThrow(/fails WHERE/);
  });

  it('round-trips ordered distinct projections and ordinary hidden sort keys', () => {
    const grouped = BF.gql_return_distinct(graph, path, ...program.returns);
    const ordered = BF.order_by(grouped, BF.asc('lemma'), BF.desc(gql_col('t', 'form')));
    const page = BF.limit(ordered, 0);
    const script = initialScript.replace('gql_return(', 'gql_return_distinct(') + `
      const ranked = order_by(result, asc("lemma"), desc(gql_col("t", "form")));
      limit(ranked, 0);`;
    expect(BF.parseScript(script)).toEqual(page);
    expect(BF.parseGql(BF.notation(page), graph)).toEqual(page);
    expect(BF.notation(page)).toContain('ORDER BY lemma ASC, t.form DESC\nLIMIT 0');
    expect(BF.parseGql('match (t) return t.form as word order by t.id desc, word limit 2;', graph)).toEqual(
      BF.limit(BF.order_by(gql_return(graph, matching(node('t')), gql_col('t', 'form').alias('word')),
        BF.desc(gql_col('t', 'id')), BF.asc('word')), 2));
    expect(program).not.toHaveProperty('distinct');
    expect(grouped).not.toHaveProperty('orderBy');
    expect(ordered).not.toHaveProperty('limit');
  });

  it('enforces ORDER BY scope, modifier order and integer limits', () => {
    for (const clause of ['t ORDER BY missing', 't ORDER BY edge1.id', 't ORDER BY t.missing',
      'DISTINCT t.form AS word ORDER BY t.id', 't ORDER BY t ASC DESC', 't LIMIT 1 ORDER BY t',
      't LIMIT -1', 't LIMIT 1.5', 't LIMIT 4294967296', 't LIMIT 2 LIMIT 1', 't ORDER BY',
      't ORDER BY ' + Array(33).fill('t').join(', ')]) {
      expect(() => BF.parseGql('MATCH (t)-[]->(m) RETURN ' + clause, graph), clause).toThrow();
    }
    expect(() => BF.order_by(BF.limit(program, 2), BF.asc('link'))).toThrow(/precede LIMIT/);
    expect(() => BF.limit(BF.limit(program, 0), 2)).toThrow(/Duplicate/);
    expect(() => BF.parseScript(initialScript + 'order_by(result, eval("token"));')).toThrow(/asc or desc/);
  });

  it('closes the graph scope at a grouped WITH and returns the aliases in authored order', () => {
    const match = 'MATCH (t:Token)-[r:HAS_LEMMA]->(m:Lemma) ';
    const group = 'WITH t.form AS token, count(r.id) AS links ';
    const query = BF.parseGql(match + group + 'RETURN links, token ORDER BY links DESC', graph);
    expect(query).toEqual(BF.order_by(gql_return(graph, path,
      gql_col('r', 'id').count().alias('links'), gql_col('t', 'form').alias('token')), BF.desc('links')));
    expect(BF.parseGql(BF.notation(query), graph)).toEqual(query);
    expect(BF.schemaOf(query)).toEqual([{ name: 'links', dtype: 'i64' }, { name: 'token', dtype: 'str' }]);
    for (const suffix of [
      'WITH count(r.id) AS links RETURN links', 'WITH t.id AS token RETURN token',
      'WITH t.id AS n, count(r.id) AS n RETURN n', group + 'RETURN token',
      group + 'RETURN token, token', group + 'RETURN links, t.form',
      group + 'RETURN DISTINCT links, token', group + 'RETURN links, token ORDER BY t.form',
      'WITH t.id AS token, count(r.unknown) AS n RETURN token, n',
    ]) expect(() => BF.parseGql(match + suffix, graph), suffix).toThrow();
  });

  it('recounts non-null inputs and rejects a split group or a fabricated count', async () => {
    const source = knowledge_graph(nodes, tbl_def({
      id: str(['a', 'b']), source: str(['t1', 't1']), target: str(['run', 'run']),
      kind: str(['HAS_LEMMA', 'HAS_LEMMA']), note: str(['known', null]),
    }));
    const query = gql_return(source, path, gql_col('t', 'form').alias('token'), gql_col('r', 'note').count().alias('known'));
    const a = { t: 't1', r: 'a', m: 'run' }, b = { ...a, r: 'b' };
    const reply = (counts: number[], bindings: BF.Result['bindings']) => ({ ok: true, output: {
      table: { columns: BF.schemaOf(query).map(field => ({ ...field, nulls: 0,
        distinct: field.name === 'known' ? new Set(counts).size : 1 })),
        rows: counts.map(known => ({ token: 'runs', known })), plan: output.table.plan }, bindings,
    } });
    const valid = reply([1], [[a, b]]);
    const run = vi.fn().mockResolvedValueOnce(valid).mockResolvedValueOnce(reply([2], [[a, b]]))
      .mockResolvedValueOnce(reply([1, 0], [[a], [b]]));
    const { baseframe } = studioApi({ kernel: { name: 'test', run } });
    await expect(baseframe.collect(query)).resolves.toMatchObject(valid);
    await expect(baseframe.collect(query)).rejects.toThrow(/COUNT differs/);
    await expect(baseframe.collect(query)).rejects.toThrow(/Duplicate group key/);
  });

  it('validates the full DISTINCT group, tuple uniqueness, order and page size', async () => {
    const grouped = BF.gql_return_distinct(graph, path, gql_col('t', 'form').alias('token'));
    const query = BF.order_by(grouped, BF.asc('token'));
    const a = { t: 't1', r: 'a', m: 'run' }, b = { ...a, r: 'b' }, c = output.bindings[0];
    const reply = (tokens: string[], bindings: BF.Result['bindings']) => ({ ok: true, output: {
      table: { columns: [{ name: 'token', dtype: 'str', nulls: 0, distinct: new Set(tokens).size }],
        rows: tokens.map(token => ({ token })), plan: output.table.plan }, bindings,
    } });
    const valid = reply(['ran', 'runs'], [[c], [a, b]]);
    const run = vi.fn().mockResolvedValueOnce(valid)
      .mockResolvedValueOnce(reply(['runs'], [[a, c]]))
      .mockResolvedValueOnce(reply(['runs'], [[a, a]]))
      .mockResolvedValueOnce(reply(['runs', 'runs'], [[a], [b]]))
      .mockResolvedValueOnce(reply(['runs', 'ran'], [[a, b], [c]]))
      .mockResolvedValueOnce(reply(['runs'], [a]))
      .mockResolvedValueOnce(valid);
    const { baseframe } = studioApi({ kernel: { name: 'test', run } });
    await expect(baseframe.collect(query)).resolves.toMatchObject(valid);
    await expect(baseframe.collect(query)).rejects.toThrow(/Projection/);
    await expect(baseframe.collect(query)).rejects.toThrow(/Duplicate path/);
    await expect(baseframe.collect(query)).rejects.toThrow(/Duplicate DISTINCT/);
    await expect(baseframe.collect(query)).rejects.toThrow(/ORDER BY/);
    await expect(baseframe.collect(query)).rejects.toThrow(/binding shape/);
    await expect(baseframe.collect(BF.limit(query, 1))).rejects.toThrow(/LIMIT/);
  });

  it('round-trips typed Node properties across BF declarations, GQL and the wire', () => {
    const source = knowledge_graph(tbl_def({
      id: str(['m']), label: str(['Method']), name: str(['collect']), enabled: DF.bool([true]),
      rank: DF.i64([1]), score: DF.f64([1.5]), note: str([null]),
    }));
    const target = node('m').with_label('Method').with_identity('m').with_property('name', 'collect')
      .with_property('enabled', true).with_property('rank', 1).with_property('score', 1.5).with_property('note', null);
    const expected = gql_return(source, matching(target), gql_col('m', 'id').alias('id'));
    const query = `MATCH (m:Method {name: "collect", id: 'm', enabled: true, rank: 1, score: 1.5, note: null})
      RETURN m AS id`;
    expect(BF.parseGql(query, source)).toEqual(expected);
    expect(BF.parseGql(BF.notation(expected), source)).toEqual(expected);
    expect(BF.parseScript(`
      const n = tbl_def({id:str(["m"]),label:str(["Method"]),name:str(["collect"]),enabled:bool([true]),
        rank:i64([1]),score:f64([1.5]),note:str([null])});
      const g = knowledge_graph(n);
      const p = matching(node("m").with_label("Method").with_identity("m").with_property("name", "collect")
        .with_property("enabled", true).with_property("rank", 1).with_property("score", 1.5).with_property("note", null));
      gql_return(g, p, gql_col("m","id").alias("id"));
    `)).toEqual(expected);
    for (const fields of ['name: false', 'missing: null', 'rank: 1.5', 'rank: 9007199254740992',
      'id: "m", id: "n"', 'note: null, note: "text"', 'name: col("id")', 'enabled: "true"']) {
      expect(() => BF.parseGql('MATCH (m {' + fields + '}) RETURN m', source)).toThrow();
    }
  });

  it('checks unprojected properties and metadata on returned witnesses', async () => {
    const run = vi.fn(async () => ({ ok: true, output }));
    const api = studioApi({ kernel: { name: 'test', run } });
    const source = { nodes: [...graph.nodes, { name: '_label', ...str([null, 'Verb', null]) }],
      links: [...graph.links, { name: '_type', ...str([null, null, 'LEMMA']) }] };
    const match = (label: string) => BF.parseGql(`MATCH (t:Verb)-[r:LEMMA]->(m {label: "${label}"})
      RETURN t.form AS token, r.id AS link, m.form AS lemma`, source);
    await expect(api.baseframe.collect(match('Lemma'))).resolves.toMatchObject({ ok: true });
    await expect(api.baseframe.collect(match('Token'))).rejects.toThrow(/property binding/);
  });

  it('refuses invalid GQL locally and never binds a projection to an anonymous Link by accident', () => {
    for (const source of [
      'MATCH (t) RETURN t.missing', 'MATCH (t) RETURN t, t',
      'MATCH (t)-[]->(m) RETURN edge1', 'MATCH (t)-[r]->(m)-[r]->(q) RETURN t',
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

  it('shows the submitted GQL and separates returned groups from contributing paths in Monitor', async () => {
    const query = gql_return(graph, path, gql_col('t', 'form').alias('word'), gql_col('r', 'id').count().alias('links'));
    const result = {
      bindings: [[{ t: 't1', r: 'a', m: 'run' }, { t: 't1', r: 'b', m: 'run' }], output.bindings],
      table: { plan: output.table.plan, columns: BF.schemaOf(query).map(c => ({ ...c, nulls: 0, distinct: 2 })),
        rows: [{ word: 'runs', links: 2 }, { word: 'ran', links: 1 }] },
    };
    const monitor = new StudioMonitor();
    const api = studioApi({ monitor, kernel: { name: 'test', run: async () => ({ ok: true, output: result }) } });
    await api.baseframe.collect(query);
    const [call] = monitor.state().calls;
    const observation = monitor.detail(call.key)?.observation;
    expect(observation?.gql).toBe(BF.notation(query));
    expect(observation?.facts).toContainEqual(['Returned rows', '2']);
    expect(observation?.facts).toContainEqual(['Contributing paths', '3']);
    await monitor.control('replay', call.key);
    expect(monitor.detail(monitor.state().calls[1].key)?.observation).toEqual(observation);
  });

  it('holds, steps and replays a validated Collections query', async () => {
    const run = vi.fn(async () => ({ ok: true, output }));
    const monitor = new StudioMonitor();
    const api = studioApi({ monitor, kernel: { name: 'test', mode: 'live', run } });
    monitor.control('pause');
    const pending = api.baseframe.collect(program);
    const [held] = monitor.state().calls;
    expect(held).toMatchObject({ status: 'held', model: 'gds.collections.baseframe.collect' });
    expect(GdsTsjsonRequestSchema.parse(monitor.detail(held.key)!.run.request.input))
      .toMatchObject({ op: 'baseframe.collect', program });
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

describe('BF source from Component edits', () => {
  it('reproduces the starting script', () => {
    expect(BF.formatScript(BF.parseScript(initialScript))).toBe(initialScript);
  });

  it.each([
    'MATCH (t:Token {id: "t1", form: "runs"}) RETURN t.id AS token LIMIT 0',
    'MATCH (m:Lemma)<-[r:HAS_LEMMA]-(t) WHERE t.id <> m.id AND t.form = "ran" RETURN DISTINCT t.form AS word ORDER BY t.form DESC LIMIT 2',
    'MATCH (t)-[r]->(m)<-[s]-(t) WITH t.form AS word, count(r.id) AS n RETURN word, n ORDER BY n DESC, word',
    'MATCH (n) WHERE n.form = null RETURN n.id AS id',
  ])('round trips %s', text => {
    const query = BF.parseGql(text, program);
    expect(BF.parseScript(BF.formatScript(query))).toEqual(query);
  });
});
