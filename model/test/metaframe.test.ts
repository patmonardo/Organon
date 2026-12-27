import { expect, it, vi } from 'vitest';
import { GdsTsjsonRequestSchema, MetaFrame, frameIdeaOf } from '@organon/logic';
import { MF } from '../src';
import { initialScript } from '../src/sdsl/metaframe/script';
import { inspectorReads } from '../examples/studio/app/api.generated';
import { StudioMonitor } from '../examples/studio/app/server/monitor';
import { studioApi } from '../examples/studio/app/server/plugin-api';

const { tbl_def, i64, str, meta_frame, tagger, feature, len_chars, col, plan } = MF;
const terms = tbl_def({
  id: i64([1, 2, 3]),
  token: str(['concept', 'judgment', 'syllogism']),
});
const program = meta_frame(terms, tagger('terms', 'noun'), [
  feature('token_len', len_chars('token')),
  feature('is_long', col('token_len').gt(7)),
  feature('lemma_len', len_chars('lemma')),
  feature('verb_flag', col('id').gt(0), 'verb'),
], plan().select_where('is_long').project('id', 'token', 'token_len'));
const output = {
  table: {
    columns: MF.schemaOf(program).map(field => ({ ...field, nulls: 0, distinct: 2 })),
    rows: [{ id: 2, token: 'judgment', token_len: 8 }, { id: 3, token: 'syllogism', token_len: 9 }],
    plan: { authored: 'FILTER', optimized: 'FILTER' },
  },
  admitted: ['token_len', 'is_long'],
  refused: [
    { feature: 'lemma_len', reason: 'unrealizable', ground: 'missing lemma' },
    { feature: 'verb_flag', reason: 'contradicts-essence', ground: 'pos=verb' },
  ],
};

it('binds the same Logic to different sources while preserving the inline program contract', () => {
  const { model, features, plan } = program;
  const logic = MF.logic(model, features, plan);
  expect(MF.Logic.parse(logic)).toEqual(logic);
  expect(MetaFrame.Program.safeParse(logic).success).toBe(false);
  expect(MetaFrame.Program.parse(MF.bind(terms, logic))).toEqual(program);
  expect(MF.Idea).toEqual(frameIdeaOf('feature'));
  expect(MF.bind(terms, logic)).toEqual(program);
  expect(() => MF.logic(MF.model('terms'), features, plan)).toThrow(/tagger/);
  expect(() => MF.logic(model, [...features, features[0]], plan)).toThrow(/Duplicate Feature/);
  expect(() => MF.bind(tbl_def({ id: i64([1]), token: i64([2]) }), logic)).toThrow(/string/);
  const withLemma = MF.bind(tbl_def({ id: i64([1]), token: str(['terms']), lemma: str(['term']) }), logic);
  expect(MF.inspect(program).features[2].inputs).toEqual([{ name: 'lemma', kind: 'missing' }]);
  expect(MF.inspect(withLemma).features[2]).toMatchObject({
    inputs: [{ name: 'lemma', kind: 'column' }], status: 'proposed',
  });
});

it('distinguishes admission from direct and indirect use by the Plan', async () => {
  const report = MF.inspect(program, MF.Result.parse(output));
  expect(report.features[0]).toMatchObject({ uses: ['projection'], usedBy: ['is_long'], status: 'admitted' });
  expect(report.features[1]).toMatchObject({ uses: ['filter'], inputs: [{ name: 'token_len', kind: 'feature' }] });
  expect(report.features[3]).toMatchObject({ requiredByPlan: false, status: 'refused', refusal: output.refused[1] });

  const indirect = { ...program, plan: plan().select_where('is_long').project('id') };
  expect(MF.inspect(indirect).features[0]).toMatchObject({ uses: [], requiredByPlan: true });
  const contradictory = {
    ...output, admitted: ['is_long'],
    refused: [...output.refused, { feature: 'token_len', reason: 'unrealizable', ground: 'missing token' }],
  };
  const run = vi.fn().mockResolvedValue({ ok: true, output: contradictory });
  await expect(studioApi({ kernel: { name: 'test', run } }).metaframe.collect(indirect))
    .rejects.toThrow(/refused Feature.*token_len/);
});

it('generates MF reads with the same program as the TypeScript builders', async () => {
  const reads = inspectorReads(studioApi());
  expect(() => plan().select_where('').project('token')).toThrow();
  expect([...reads.keys()].filter(id => id.startsWith('metaframe.')).sort())
    .toEqual(['metaframe.collect', 'metaframe.compile']);
  expect(await reads.get('metaframe.compile')!({ script: initialScript })).toEqual(program);
  expect(MF.parseScript(initialScript.replace('.select_where("is_long")', ''))).toEqual({
    ...program, plan: { project: program.plan.project },
  });
});

it('rejects malformed designs before dispatch and leaves missing text evidence to admission', async () => {
  const run = vi.fn();
  const api = studioApi({ kernel: { name: 'test', run } });
  for (const script of [
    initialScript + 'process.exit()',
    initialScript.replace('bind(terms, design)', 'bind(terms, other)'),
    initialScript.replace('bind(terms, design)', 'bind(other, design)'),
    initialScript.replace('const result', 'const design'),
    initialScript.replace('.gt(7)', '.eval(7)'),
    initialScript.replace('feature("verb_flag"', 'feature("token"'),
    initialScript.replace('select_where("is_long")', 'select_where("token")'),
    initialScript.replace('len_chars("token")', 'len_chars("id")'),
    initialScript.replace('"noun"', '"unknown"'),
  ]) await expect(api.metaframe.compile({ script })).rejects.toThrow();
  await expect(api.metaframe.collect.fromJson({ ...program, features: Array(17).fill(program.features[0]) })).rejects.toThrow();
  expect(run).not.toHaveBeenCalled();
});

it('keeps the raw contract structural and checks a bound Plan before Agent dispatch', async () => {
  const run = vi.fn();
  const invalid = { ...program, plan: { project: ['undeclared'] } };
  expect(MetaFrame.Program.parse(invalid)).toEqual(invalid);
  const { createAgentApi } = await import('../src/sdsl/agent.generated');
  const api = createAgentApi({ name: 'test', run });
  await expect(api.collections.metaframe.collect({
    user: { username: 'studio' }, databaseId: 'studio', program: invalid,
  })).rejects.toThrow(/Unknown projection/);
  expect(run).not.toHaveBeenCalled();
});

it('holds, steps and replays a single MetaFrame request with the admission record', async () => {
  const run = vi.fn(async () => ({ ok: true, output }));
  const monitor = new StudioMonitor();
  const api = studioApi({ monitor, kernel: { name: 'test', mode: 'live', run } });
  monitor.control('pause');
  const pending = api.metaframe.collect(program);
  const [held] = monitor.state().calls;
  expect(held).toMatchObject({ status: 'held', model: 'gds.collections.metaframe.collect' });
  expect(GdsTsjsonRequestSchema.parse(monitor.detail(held.key)!.run.request.input))
    .toMatchObject({ op: 'metaframe.collect', program });
  const proposal = monitor.detail(held.key)?.observation;
  expect(proposal?.methods).toEqual(['metaframe.collect']);
  expect(proposal?.facts).toContainEqual(['Proposed', 'token_len, is_long, lemma_len, verb_flag']);
  expect(proposal?.facts.some(([name]) => name === 'Admitted')).toBe(false);
  expect(run).not.toHaveBeenCalled();
  monitor.control('step');
  expect(await pending).toMatchObject({ ok: true, output });
  const returned = monitor.detail(held.key)?.observation;
  expect(returned?.facts).toContainEqual(['Admitted', 'token_len, is_long']);
  expect(returned?.facts).toContainEqual(['Refused', 'lemma_len · unrealizable, verb_flag · contradicts-essence']);
  monitor.control('resume');
  expect(await monitor.control('replay', held.key)).toEqual({ ok: true, output });
  expect(run).toHaveBeenCalledOnce();
});

it('checks the admission partition and the appearance against the Plan', async () => {
  const run = vi.fn();
  const api = studioApi({ kernel: { name: 'test', run } });
  for (const changes of [
    { admitted: ['token_len'] },
    { admitted: ['token_len', 'is_long', 'verb_flag'] },
    { admitted: ['token_len', 'verb_flag'], refused: [output.refused[0], { ...output.refused[1], feature: 'is_long' }] },
    { table: { ...output.table, columns: [...output.table.columns].reverse() } },
  ]) {
    run.mockResolvedValueOnce({ ok: true, output: { ...output, ...changes } });
    await expect(api.metaframe.collect(program)).rejects.toThrow();
  }
});

it('parses Boolean set composition and checks both operands before dispatch', () => {
  const script = `const rows = tbl_def({ first: i64([1, 2]), second: i64([2, 2]) });
    meta_frame(rows, tagger("readings", "noun"), [
      feature("a", col("first").ge(2)), feature("b", col("second").ge(2)),
      feature("selected", set_op("difference", "a", "b")),
    ], plan().select_where("selected").project("first"));`;
  const program = MF.parseScript(script);
  expect(program.features[2]).toEqual(feature('selected', MF.set_op('difference', 'a', 'b')));
  expect(MF.inspect(program).features.filter(f => f.requiredByPlan).map(f => f.feature.name))
    .toEqual(['a', 'b', 'selected']);
  expect(() => MF.parseScript(script.replace('"a", "b"', '"first", "b"'))).toThrow(/Boolean/);
  expect(() => MF.parseScript(script.replace('"a", "b"', '"a", "absent"'))).toThrow(/Boolean/);
  expect(() => MF.parseScript(script.replace('"difference"', '"invalid"'))).toThrow();
});

it('plans images over a projected text function and Boolean predicates', () => {
  const script = `const rows = tbl_def({ id: str(["t1","t2"]), word: str(["x","x"]), a: bool([true,false]) });
    meta_frame(rows, tagger("readings","noun"), [feature("b",col("a").eq(true))],
      plan().image("id","word","a","b").project("id","word","a","b"));`;
  expect(MF.parseScript(script).plan).toEqual(plan().image('id','word','a','b').project('id','word','a','b'));
  expect(MF.inspect(MF.parseScript(script)).features[0].uses).toEqual(['projection', 'image']);
  expect(() => MF.parseScript(script.replace('image("id"', 'image("a"'))).toThrow(/text/);
  expect(() => MF.parseScript(script.replace('project("id","word","a","b")', 'project("id","word","b")'))).toThrow(/Boolean/);
});

it('checks the returned image and all preimage witnesses against the projected rows', async () => {
  const program = meta_frame(tbl_def({ id: str(['t1', 't2']), word: str(['x', 'x']) }),
    tagger('terms', 'noun'), [feature('a', col('id').eq('t1'))],
    plan().image('id', 'word', 'a').project('id', 'word', 'a'));
  const output = {
    table: {
      columns: MF.schemaOf(program).map(f => ({ ...f, nulls: 0, distinct: f.name === 'word' ? 1 : 2 })),
      rows: [{ id: 't1', word: 'x', a: true }, { id: 't2', word: 'x', a: false }],
      plan: { authored: 'SELECT', optimized: 'SELECT' },
    },
    admitted: ['a'], refused: [],
    images: [{ predicate: 'a', values: ['x'], preimage: ['t1', 't2'] }],
  };
  const run = vi.fn(async () => ({ ok: true, output }));
  const api = studioApi({ kernel: { name: 'test', run } });
  await expect(api.metaframe.collect(program)).resolves.toMatchObject({ ok: true, output });
  output.images[0].preimage = ['t1', 't1'];
  await expect(api.metaframe.collect(program)).rejects.toThrow(/preimage/);
});
