import { formatScript, parseGql, parseScript } from '../src/sdsl/baseframe';
import { initialScript } from '../src/sdsl/baseframe/script';
import { columns, componentHref, components, editRow, rowFields } from '../examples/studio/app/data/baseframe/components';
import { expect, it } from 'vitest';
import recording from '../../gds/fixtures/collections/dataset/baseframe/dataset_bf_path_gql_surprisal.json';
import { BaseFrameStudies, projectEstimate } from '../examples/studio/app/schema/baseframe';

it('retains the Tokens behind a projected BaseFrame estimate', () => {
  const { surprisal } = BaseFrameStudies.parse(recording);
  const sing = surprisal.rows.find(row => row.word === 'sing')!;
  expect(projectEstimate(sing)).toEqual({ word: 'sing', n: 2, p: 0.25, bits: 2 });
  expect(sing.ids).toEqual(['t2', 't6']);
  sing.ids.pop();
  expect(BaseFrameStudies.safeParse({ ...recording, surprisal }).success).toBe(false);
});

it('rejects a walk that reuses a Link or a plan that changes the result type', () => {
  const { walks } = BaseFrameStudies.parse(recording);
  const row = walks.rows[0];
  row.second = row.first;
  expect(BaseFrameStudies.safeParse({ ...recording, walks }).success).toBe(false);

  const stale = structuredClone(recording);
  stale.walks.plan.optimizedOps[0].fields[0].dtype = 'Int64';
  expect(BaseFrameStudies.safeParse(stale).success).toBe(false);
});

it('opens the three inline editors by their Oculus names', () => {
  expect(components.map(componentHref)).toEqual([
    '/baseframe?component=node', '/baseframe?component=link', '/baseframe?component=path',
  ]);
});

it('keeps Node and Link edits consistent with the Path', () => {
  const original = parseGql('MATCH (t {id: "t1"})-[a]->(m)<-[b]-(t {id: "t1"}) RETURN m', parseScript(initialScript));
  const fields = rowFields(original.nodes, 0);
  const renamed = editRow(original, 'node', 0, { ...fields, id: 'renamed' });
  expect(rowFields(original.links, 0).source).toBe('t1');
  expect(rowFields(renamed.links, 0).source).toBe('renamed');
  expect(rowFields(renamed.links, 1).source).toBe('renamed');
  expect(renamed.path.start.identity).toBe('renamed');
  expect(renamed.path.links[1].target.identity).toBe('renamed');
  expect(() => editRow(original, 'node', 0, null)).toThrow(/redirect/);
  expect(() => editRow(original, 'node', 0, { ...fields, id: 'run' })).toThrow(/Duplicate Node/);
  expect(() => editRow(original, 'link', 0, { ...rowFields(original.links, 0), target: 'missing' })).toThrow(/Unknown target/);
  const redirected = editRow(renamed, 'link', 2, { ...rowFields(renamed.links, 2), source: 'renamed' });
  const removed = editRow(redirected, 'node', 1, null);
  expect(removed.nodes[0].values).toEqual(['renamed', 'run']);
  expect(parseScript(formatScript(removed))).toEqual(removed);
});

it('creates a first Link and edits typed nullable properties on a Node-only graph', () => {
  const input = parseScript(`const data = tbl_def({
    id: str(["a"]), label: str(["Item"]), active: bool([false]), n: i64([2]), score: f64([null]),
  });
  const g = knowledge_graph(data);
  const p = matching(node("n"));
  gql_return(g, p, gql_col("n", "id").alias("item"));`);
  const fields = { id: 'b', label: 'Item', active: 'true', n: '42', score: '1.5' };
  expect(() => editRow(input, 'node', 1, { ...fields, n: '2.5' })).toThrow(/i64/);
  const added = editRow(input, 'node', 1, fields);
  expect(added.nodes.map(c => c.values[1])).toEqual(['b', 'Item', true, 42, 1.5]);
  expect(columns(added, 'link').map(c => c.name)).toEqual(['id', 'source', 'target', 'kind']);
  const connected = editRow(added, 'link', 0, { id: 'r', source: 'a', target: 'b', kind: 'NEXT' });
  const query = parseGql('MATCH (s)-[r:NEXT]->(t) WHERE t.n >= 1 RETURN t.id AS target', connected);
  expect(parseScript(formatScript(query))).toEqual(query);
  expect(() => editRow(query, 'link', 0, null)).toThrow(/Node match/);
  expect(editRow(connected, 'link', 0, null)).toEqual(added);
  expect(parseScript(formatScript(added))).toEqual(added);
});
