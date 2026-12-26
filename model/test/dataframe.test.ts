import { describe, expect, it, vi } from 'vitest';
import { GdsTsjsonRequestSchema } from '@organon/logic';
import { DF } from '../src';
import { connectApplicationServer } from '../src/execution/application-rest';
import { initialScript } from '../src/sdsl/dataframe/script';
import { windowScript } from '../examples/studio/app/data/dataframe/windows';
import { DoctrineRecordings } from '../examples/studio/app/schema/dataframe';
import recording from '../../gds/fixtures/collections/dataframe/dataframe_windows.json';
import { inspectorReads } from '../examples/studio/app/api.generated';
import { StudioMonitor } from '../examples/studio/app/server/monitor';
import { studioApi } from '../examples/studio/app/server/plugin-api';

const { col, lit, tbl_def, i64, f64, bool, str, filter, select, schemaOf } = DF;
const frame = tbl_def({ id: i64([1, 2, 3]), score: f64([10, 25, 40]) });
const program = select(filter(frame, col('score').gt(lit(20))), col('id'), col('score').mul(2).alias('double'));
const output = {
  columns: [
    { name: 'id', dtype: 'i64', nulls: 0, distinct: 2 },
    { name: 'double', dtype: 'f64', nulls: 0, distinct: 2 },
  ],
  rows: [{ id: 2, double: 50 }, { id: 3, double: 80 }],
  plan: { authored: 'SELECT', optimized: 'SELECT' },
};

describe('DataFrame Plugin', () => {
  it('compiles both live Windows studies from the recorded observations through the typed DF API', async () => {
    const observations = DoctrineRecordings.shape.windows.parse(recording);
    const source = tbl_def({
      event: i64([102, 203, 101, 201, 103, 202]), run: str(['red', 'blue', 'red', 'blue', 'red', 'blue']),
      tick: i64([2, 3, 1, 1, 3, 2]), signal: i64([12, 4, 20, 8, 4, 6]),
    });
    const keep = col('event').ne(101);
    const annotate = (df: DF.Program) => select(df, col('event'), col('run'), col('signal'),
      col('signal').count().over('run').alias('n'), col('signal').mean().over('run').alias('mean'),
      col('event').shift(1).over('run', 'tick').alias('previous'));
    const { dataframe } = studioApi({ kernel: { name: 'test', run: vi.fn() } });
    for (const placement of ['before', 'after'] as const) {
      const script = windowScript(observations, placement);
      const compiled = await dataframe.compile({ script });
      expect(compiled).toEqual(placement === 'before' ? annotate(filter(source, keep)) : filter(annotate(source), keep));
      expect(schemaOf(compiled).slice(-3)).toEqual([
        { name: 'n', dtype: 'i64' }, { name: 'mean', dtype: 'f64' }, { name: 'previous', dtype: 'i64' },
      ]);
    }
  });

  it('checks window inputs against the preceding projection and keeps windows out of predicates', () => {
    const source = tbl_def({ run: str(['a', 'b']), x: i64([1, 2]) });
    const projected = select(source, col('run').alias('group'), col('x'));
    const mean = col('x').mean().over('group').alias('avg');
    expect(schemaOf(filter(select(projected, mean), col('avg').gt(1)))).toEqual([{ name: 'avg', dtype: 'f64' }]);
    expect(() => select(source, col('run').alias('group'), mean)).toThrow(/Unknown window column/);
    expect(() => select(source, col('run').mean().over('run'))).toThrow(/numeric/);
    expect(() => select(source, col('x').shift(1).over('run', 'tick'))).toThrow(/Unknown window column/);
    expect(() => select(source, col('x').shift(1001).over('run', 'x'))).toThrow();
    expect(() => select(source, col('x'), col('x').count().over('run'))).toThrow(/Duplicate/);
    expect(() => DF.parseScript('filter(tbl_def({x:i64([1])}), col("x").mean().over("x"))')).toThrow(/select/);
    expect(() => DF.parseScript('col("x").shift(1).over("run")')).toThrow(/Expected/);
    expect(() => DF.parseScript('col("x").mean().constructor("x")')).toThrow(/Expected over/);
    expect(DF.Program.safeParse({ ...source, steps: [{ op: 'filter', predicate: mean.expression }] }).success).toBe(false);
  });

  it('compiles the same TSJSON from typed calls, the editor and the generated API without dispatch', async () => {
    const run = vi.fn();
    const api = studioApi({ kernel: { name: 'test', run } });
    const reads = inspectorReads(api);
    expect(frame.steps).toEqual([]);
    expect(JSON.parse(JSON.stringify(program))).toEqual(DF.parseScript(initialScript));
    expect(await reads.get('dataframe.compile')!({ script: initialScript })).toEqual(program);
    expect(reads.has('dataframe.collect')).toBe(true);
    expect(run).not.toHaveBeenCalled();
    expect(schemaOf(program)).toEqual([{ name: 'id', dtype: 'i64' }, { name: 'double', dtype: 'f64' }]);
  });

  it('resolves projected names and checks operand types after each step', () => {
    const source = tbl_def({ label: str(['a', null]), active: bool([true, false]) });
    const projected = select(filter(source, col('active')), col('label').eq('a').alias('first'));
    expect(schemaOf(filter(projected, col('first')))).toEqual([{ name: 'first', dtype: 'bool' }]);
    expect(() => filter(projected, col('active'))).toThrow(/Unknown column/);
    expect(() => select(source, col('label').gt(2))).toThrow(/Invalid gt/);
    expect(() => select(frame, col('score').div(0))).toThrow(/Division by zero/);
    expect(() => select(frame, col('id'), col('score').alias('id'))).toThrow(/Duplicate/);
    expect(() => filter(frame, col('id'))).toThrow(/Boolean/);
    expect(() => tbl_def({ a: i64([1]), b: str(['a', 'b']) })).toThrow(/equal lengths/);
    expect(() => tbl_def({ a: i64([Number.MAX_SAFE_INTEGER + 1]) })).toThrow();
  });

  it('accepts only the DF language and bounded, typed payloads', async () => {
    const run = vi.fn();
    const { dataframe } = studioApi({ kernel: { name: 'test', run } });
    const script = "const d = tbl_def({ x: str(['a',null]) }); // predicate\n filter(d, col('x').ne(lit('b')))";
    expect(DF.parseScript(script)).toEqual(filter(tbl_def({ x: str(['a', null]) }), col('x').ne('b')));
    for (const script of ['process.exit()', 'eval("1")', 'col("id").constructor(1)', initialScript + ' fetch("url")']) {
      await expect(dataframe.compile({ script })).rejects.toThrow();
    }
    for (const invalid of [{ ...program, user: {} }, { ...program, steps: [{ op: 'write' }] },
      { columns: [{ name: 'a', dtype: 'i64', values: Array(1001).fill(1) }], steps: [] }]) {
      await expect(dataframe.collect.fromJson(invalid)).rejects.toThrow();
    }
    expect(run).not.toHaveBeenCalled();
  });

  it('holds the validated Logic request, steps once and replays without re-collecting', async () => {
    const run = vi.fn(async () => ({ ok: true, output }));
    const monitor = new StudioMonitor();
    const api = studioApi({ monitor, kernel: { name: 'test', mode: 'live', run } });
    monitor.control('pause');
    const pending = api.dataframe.collect(program);
    const [held] = monitor.state().calls;
    expect(held).toMatchObject({ status: 'held', api: 'Direct Collect', model: 'gds.collections.dataframe.collect' });
    const request = monitor.detail(held.key)!.run.request.input;
    expect(GdsTsjsonRequestSchema.parse(request)).toMatchObject({ op: 'dataframe.collect', program });
    expect(run).not.toHaveBeenCalled();
    monitor.control('step');
    expect(await pending).toEqual({ source: { port: 'test', mode: 'live' }, ok: true, output });
    expect(monitor.detail(held.key)?.trace).toHaveLength(2);
    monitor.control('resume');
    expect(await monitor.control('replay', held.key)).toEqual({ ok: true, output });
    expect(run).toHaveBeenCalledOnce();
  });

  it('checks the returned profile, rows and projected schema even on empty results', async () => {
    const run = vi.fn().mockResolvedValueOnce({ ok: true, output: { ...output, rows: [] } })
      .mockResolvedValueOnce({ ok: true, output: { ...output, rows: [],
        columns: [{ name: 'another', dtype: 'i64', nulls: 0, distinct: 0 }] } })
      .mockResolvedValueOnce({ ok: false, error: { message: 'Kernel refused' } });
    const { dataframe } = studioApi({ kernel: { name: 'test', mode: 'mock', run } });
    await expect(dataframe.collect(program)).rejects.toThrow(/profile/);
    await expect(dataframe.collect(program)).rejects.toThrow(/projection/);
    expect(await dataframe.collect(program)).toMatchObject({ ok: false, error: { message: 'Kernel refused' } });
  });

  it('keeps scope and transport local to Studio and checks the REST operation', async () => {
    const send = vi.fn()
      .mockResolvedValueOnce(Response.json({ ok: true, op: 'dataframe.collect', data: output }))
      .mockResolvedValueOnce(Response.json({ ok: true, op: 'other', data: output }));
    vi.stubGlobal('fetch', send);
    vi.stubEnv('ORGANON_APP_TOKEN', 'test-only');
    vi.stubEnv('ORGANON_APP_PORT', '9900');
    vi.stubEnv('ORGANON_WORKBENCH_DATABASE', 'test-scope');
    try {
      await expect(studioApi({ host: 'outside.example' }).dataframe.collect(program)).rejects.toThrow(/localhost/);
      await expect(connectApplicationServer().run({
        model: { id: 'gds.collections.baseframe.collect' },
        input: { facade: 'collections', op: 'dataframe.collect', program },
      })).rejects.toThrow(/model and operation disagree/);
      expect(send).not.toHaveBeenCalled();
      const { dataframe } = studioApi({ host: 'localhost:3001' });
      expect(await dataframe.collect(program)).toMatchObject({ ok: true, source: { port: 'applications-rest' } });
      const [url, request] = send.mock.calls[0];
      expect(url).toBe('http://127.0.0.1:9900/v0.3/collections/dataframe.collect');
      expect(JSON.parse(request.body)).toMatchObject({ databaseId: 'test-scope', program });
      expect(request.body).not.toContain('test-only');
      await expect(dataframe.collect(program)).rejects.toThrow(/Unexpected Collections response/);
    } finally {
      vi.unstubAllEnvs();
      vi.unstubAllGlobals();
    }
  });
});
